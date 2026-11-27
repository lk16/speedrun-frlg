//! The cartridge save with the options already set (journal `2026-11-27-22-00-sound-seed.md`,
//! plan param `options_save`): Fast text, battle scene Off, battle style Set, button mode L=A.
//! New Game keeps the options (`decompiled/src/new_game.c:107-150` never calls
//! `SetDefaultOptions`; defaults apply only to an empty or invalid save,
//! `title_screen.c:739-741`).
//!
//! L=A only ORs A into `newKeys` / `heldKeys` when L is pressed (`decompiled/src/main.c:327-333`);
//! the controller never presses L (`keys::L` is not used under `crates/frlg-human/src`), so every
//! controller input is unchanged. The button mode also gates the help system
//! (`help_system_util.c:46-49`), which only draws on START in the Help mode.
use std::path::Path;

use frlg_emu::{Emu, SymbolTable};

/// `CalculateChecksum` (`decompiled/src/save.c:614-628`).
fn sector_checksum(data: &[u8]) -> u16 {
    let mut c: u32 = 0;
    for w in data.chunks_exact(4) {
        c = c.wrapping_add(u32::from_le_bytes([w[0], w[1], w[2], w[3]]));
    }
    ((c >> 16).wrapping_add(c)) as u16
}

/// Builds a 128 KiB flash image in the game's own format (`decompiled/include/save.h:8-30,63-71`,
/// `decompiled/src/save.c:43-72`): SaveBlock2, SaveBlock1 and PokemonStorage, each cut into
/// 3968-byte chunks, one per sector, with id / checksum / signature 0x08012025 / counter footers.
/// `slots` 1 fills slot 1 (counter 2) and leaves slot 2 erased; 2 fills both (counters 2, 3).
pub fn build_flash(sb2: &[u8], sb1: &[u8], pc: &[u8], slots: u32) -> Vec<u8> {
    const SDATA: usize = 3968;
    let mut f = vec![0xFFu8; 0x20000];
    let mut chunks: Vec<&[u8]> = vec![sb2];
    chunks.extend(sb1.chunks(SDATA));
    chunks.extend(pc.chunks(SDATA));
    assert_eq!(chunks.len(), 14);
    for slot in 0..slots as usize {
        for (id, c) in chunks.iter().enumerate() {
            let base = (slot * 14 + id) * 0x1000;
            let sec = &mut f[base..base + 0x1000];
            sec[..SDATA].fill(0);
            sec[..c.len()].copy_from_slice(c);
            sec[SDATA..0xFF4].fill(0);
            sec[0xFF4..0xFF6].copy_from_slice(&(id as u16).to_le_bytes());
            let ck = sector_checksum(&c[..c.len() / 4 * 4]);
            sec[0xFF6..0xFF8].copy_from_slice(&ck.to_le_bytes());
            sec[0xFF8..0xFFC].copy_from_slice(&0x0801_2025u32.to_le_bytes());
            // The slot read is `gSaveCounter % 2` (`save.c:444`), so slot 1 needs an even
            // counter: 2 for slot 1, 3 for slot 2 (the newer one wins, `save.c:520-534`).
            sec[0xFFC..0x1000].copy_from_slice(&(slot as u32 + 2).to_le_bytes());
        }
    }
    f
}

/// The save image: a default save (`Sav2_ClearSetDefault` after 1000 idle frames of a no-save
/// boot) with Fast / Off / Set / L=A written into SaveBlock2 (`global.h:337-341`), in slot 1.
pub fn options_save(rom: &Path, sym: &Path) -> Result<Vec<u8>, String> {
    let syms = SymbolTable::load(sym).map_err(|e| e.to_string())?;
    let mut e = Emu::new(rom).map_err(|e| e.to_string())?;
    frlg_emu::boot_with_default_bios(&mut e).map_err(|e| e.to_string())?;
    e.reset();
    e.idle(1000);
    let addr = |n: &str| syms.get(n).ok_or(format!("no symbol {n}"));
    let p2 = e.read32(addr("gSaveBlock2Ptr")?.addr);
    let p1 = e.read32(addr("gSaveBlock1Ptr")?.addr);
    let pp = e.read32(addr("gPokemonStoragePtr")?.addr);
    let mut sb2 = e.read_bytes(p2, addr("gSaveBlock2")?.size);
    let sb1 = e.read_bytes(p1, addr("gSaveBlock1")?.size);
    let pc = e.read_bytes(pp, addr("gPokemonStorage")?.size);
    sb2[0x13] = 2; // OPTIONS_BUTTON_MODE_L_EQUALS_A
    let mut o = u16::from_le_bytes([sb2[0x14], sb2[0x15]]);
    o = (o & !7) | 2; // text speed Fast
    o |= 1 << 10; // battle scene Off
    o |= 1 << 9; // battle style Set
    sb2[0x14..0x16].copy_from_slice(&o.to_le_bytes());
    Ok(build_flash(&sb2, &sb1, &pc, 1))
}

/// Attach the options save to a recorder booted from reset and reset again, as the game reads
/// the flash at boot.
pub fn attach(rec: &mut frlg_route::Recorder, save: &[u8]) -> Result<(), String> {
    rec.emu().load_save_bytes(save).map_err(|e| e.to_string())?;
    rec.emu().reset();
    Ok(())
}
