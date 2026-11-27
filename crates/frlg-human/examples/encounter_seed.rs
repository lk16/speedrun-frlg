//! Encounter-seed tools (journal `human-run/journal/2026-11-27-*-encounter-seed.md`).
//!
//!     encounter_seed title <rom> <sym> <lo> <hi> <threads> > title.tsv
//!         Power-on with **no input** until one A tap on frame `d` (absolute frames from reset,
//!         `lo <= d < hi`), then run to the title exit. Prints `d  ready  tid  wild_state`:
//!         `ready` 1 if the title was reading A on that frame (`Task_TitleScreenMain` scene 3 /
//!         state 1, `decompiled/src/title_screen.c:443-444,615-653`), `tid` = `gTrainerId` = the TM1
//!         value of `SeedRngAndSetTrainerId` (`src/main.c:264-269`), `wild_state` =
//!         `sWildEncounterData.rngState` after `SeedWildEncounterRng(Random())`
//!         (`src/new_game.c:103`, `src/wild_encounter.c:661-664`).
//!     encounter_seed trace <rom> <sym> <run.ilog> <end> <out.tsv> [<state> <start>]
//!         Replays a played run's log from reset and writes one row per completed player step
//!         (map or tile change) and per battle start: frame, map, x, y, land, behavior, the wild
//!         data (`wild_encounter.c:24-32`), `gRngValue`, battle type flags.
//!     encounter_seed boot <rom> <sym> <frames> [<press>|- [<save.sav>]] > timeline.tsv
//!         Power-on with no input (optionally one A tap on frame `press`) and print one row per
//!         frame: `frame  r g b` (mean screen colour, 0-255) and the title task's scene*16+state
//!         (-1 if no `Task_TitleScreenMain`). Anchors a video's boot to our frame count
//!         (`human-run/video-analysis/main97-target-frame.md`).
//!     encounter_seed poke <rom> <sym> <state_in> <state_out> <wild_state>
//!         Writes `sWildEncounterData.rngState` in a savestate (validation only: plays the path
//!         from a checkpoint as if the title press had produced `wild_state`).
use std::io::Write;
use std::path::Path;

use frlg_emu::{keys, Emu, InputLog, SymbolTable};
use frlg_route::world::World;
use frlg_route::Observer;

fn title_ready(e: &mut Emu, syms: &SymbolTable, tasks: u32) -> Option<u16> {
    for i in 0..16u32 {
        let base = tasks + i * 40;
        if e.read8(base + 4) != 0
            && matches!(syms.covering(e.read32(base)), Some((n, _)) if n == "Task_TitleScreenMain")
        {
            return Some(e.read16(base + 8) * 16 + e.read16(base + 10));
        }
    }
    None
}

fn boot(rom: &Path) -> Emu {
    let mut emu = Emu::new(rom).expect("rom");
    frlg_emu::boot_with_default_bios(&mut emu).expect("bios");
    emu.reset();
    emu
}

fn title(a: &[String]) {
    let rom = Path::new(&a[0]);
    let syms = SymbolTable::load(Path::new(&a[1])).expect("sym");
    let (lo, hi): (usize, usize) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let threads: usize = a[4].parse().unwrap();
    let tasks = syms.get("gTasks").unwrap().addr;
    let tid = syms.get("gTrainerId").unwrap().addr;
    let wild = syms.get("sWildEncounterData").unwrap().addr;
    let cb2 = syms.get("gMain").unwrap().addr + 4;
    let chunk = (hi - lo).div_ceil(threads);
    let rows: Vec<Vec<String>> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                let syms = &syms;
                sc.spawn(move || {
                    let a0 = lo + t * chunk;
                    let a1 = (a0 + chunk).min(hi);
                    let mut out = vec![];
                    if a0 >= a1 {
                        return out;
                    }
                    let mut e = boot(rom);
                    e.idle(a0 as u32);
                    for d in a0..a1 {
                        let st = e.save_state().unwrap();
                        let ready = title_ready(&mut e, syms, tasks) == Some(3 * 16 + 1);
                        e.step(keys::A);
                        let mut wst = 0u32;
                        let mut tv = 0u16;
                        if ready {
                            // Until the title's CB2 is gone (the seed is read on the fade's end).
                            for _ in 0..600 {
                                let f = e.read32(cb2);
                                if !matches!(syms.covering(f), Some((n, _)) if n == "CB2_TitleScreenRun")
                                {
                                    break;
                                }
                                e.step(0);
                            }
                            wst = e.read32(wild);
                            tv = e.read16(tid);
                        }
                        out.push(format!("{d}\t{}\t{tv}\t{wst}", ready as u8));
                        e.load_state(&st).unwrap();
                        e.step(0);
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut o = std::io::stdout().lock();
    for r in rows.into_iter().flatten() {
        writeln!(o, "{r}").unwrap();
    }
}

fn trace(a: &[String]) {
    let rom = Path::new(&a[0]);
    let syms = SymbolTable::load(Path::new(&a[1])).expect("sym");
    let wild = syms.get("sWildEncounterData").unwrap().addr;
    let obs = Observer::new(syms.clone()).expect("obs");
    let log = InputLog::decode(&std::fs::read(&a[2]).expect("ilog")).expect("ilog");
    let end: usize = a[3].parse().unwrap();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&a[4]).expect("out"));
    writeln!(
        out,
        "frame\tmap\tx\ty\tland\tbehavior\twild_rng\tprev_beh\tbuff\tsteps\tgrng\tbattle\tbflags"
    )
    .unwrap();
    let mut world = World::load().expect("world");
    let mut e = boot(rom);
    // Optional: start from a savestate taken at log frame `start` (a poked checkpoint).
    let start: usize = if a.len() >= 7 {
        e.load_state_file(Path::new(&a[5])).expect("state");
        a[6].parse().unwrap()
    } else {
        0
    };
    let mut last: Option<((u8, u8), (i16, i16))> = None;
    let mut last_wild = (0u32, 0u16, 0u16, 0u8);
    let mut was_battle = false;
    for (i, &k) in log.frames.iter().enumerate().take(end).skip(start) {
        e.step(k);
        if obs.player_avatar_flags(&mut e) == 0 {
            continue;
        }
        let (Some(m), Some(p)) = (obs.map(&mut e), obs.pos(&mut e)) else {
            continue;
        };
        let w = (
            e.read32(wild),
            e.read16(wild + 4),
            e.read16(wild + 6),
            e.read8(wild + 8),
        );
        let b = obs.in_battle(&mut e);
        let started = b && !was_battle;
        was_battle = b;
        if Some((m, p)) != last || w != last_wild || started {
            let (land, beh) = world
                .map(m)
                .ok()
                .and_then(|md| md.tile(p.0, p.1))
                .map_or((0, 0), |t| (t.land as u8, t.behavior));
            let name = world.map_name(m).unwrap_or("?").to_string();
            writeln!(
                out,
                "{}\t{name}\t{}\t{}\t{land}\t{beh}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                i + 1,
                p.0,
                p.1,
                w.0,
                w.1,
                w.2,
                w.3,
                obs.rng(&mut e),
                b as u8,
                if started {
                    obs.battle_type_flags(&mut e)
                } else {
                    0
                }
            )
            .unwrap();
            last = Some((m, p));
            last_wild = w;
        }
    }
}

fn poke(a: &[String]) {
    let syms = SymbolTable::load(Path::new(&a[1])).expect("sym");
    let wild = syms.get("sWildEncounterData").unwrap().addr;
    let v: u32 = a[4].parse().unwrap();
    let mut e = boot(Path::new(&a[0]));
    e.load_state_file(Path::new(&a[2])).expect("state");
    for (i, b) in v.to_le_bytes().iter().enumerate() {
        e.write8(wild + i as u32, *b);
    }
    assert_eq!(e.read32(wild), v);
    e.save_state_file(Path::new(&a[3])).expect("save");
}

fn boot_timeline(a: &[String]) {
    let rom = Path::new(&a[0]);
    let syms = SymbolTable::load(Path::new(&a[1])).expect("sym");
    let n: u32 = a[2].parse().unwrap();
    let press: Option<u32> = a
        .get(3)
        .filter(|v| v.as_str() != "-")
        .map(|v| v.parse().unwrap());
    let save = a.get(4).and_then(|p| read_save_arg(p));
    let tasks = syms.get("gTasks").unwrap().addr;
    let mut e = boot_save(rom, save.as_deref());
    let mut o = std::io::stdout().lock();
    writeln!(o, "frame\tr\tg\tb\ttitle").unwrap();
    for f in 0..n {
        let k = if press == Some(f) { keys::A } else { 0 };
        e.step(k);
        let px = e.screen_rgba();
        let cnt = (px.len() / 4) as u64;
        let (mut r, mut g, mut b) = (0u64, 0u64, 0u64);
        for c in px.chunks_exact(4) {
            r += c[0] as u64;
            g += c[1] as u64;
            b += c[2] as u64;
        }
        let t = title_ready(&mut e, &syms, tasks).map_or(-1, |v| v as i32);
        // Row = the screen after the frame stepped with index f (frame number f+1 shown).
        writeln!(o, "{f}\t{}\t{}\t{}\t{t}", r / cnt, g / cnt, b / cnt).unwrap();
    }
}

/// Boot with an optional cartridge save attached (`-` = none, as `boot`).
fn boot_save(rom: &Path, save: Option<&[u8]>) -> Emu {
    let mut e = boot(rom);
    if let Some(s) = save {
        e.load_save_bytes(s).expect("attach save");
        e.reset();
    }
    e
}

fn read_save_arg(p: &str) -> Option<Vec<u8>> {
    (p != "-").then(|| std::fs::read(p).expect("save file"))
}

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
fn build_flash(sb2: &[u8], sb1: &[u8], pc: &[u8], slots: u32) -> Vec<u8> {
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

/// `mksave <rom> <sym> <state|-> <sound> <button> <slots> <out.sav>`: the save blocks of a
/// savestate (or, with `-`, of a no-save boot after `Sav2_ClearSetDefault`, i.e. a fresh
/// default save) with `optionsSound` (`global.h:340`, 0 mono / 1 stereo) and
/// `optionsButtonMode` (`global.h:337`, 0 Help / 1 LR / 2 L=A) overridden.
fn mksave(a: &[String]) {
    let rom = Path::new(&a[0]);
    let syms = SymbolTable::load(Path::new(&a[1])).expect("sym");
    let sound: u8 = a[3].parse().unwrap();
    let button: u8 = a[4].parse().unwrap();
    let slots: u32 = a[5].parse().unwrap();
    let mut e = boot(rom);
    if a[2] == "-" {
        e.idle(1000);
    } else {
        e.load_state_file(Path::new(&a[2])).expect("state");
    }
    let p2 = e.read32(syms.get("gSaveBlock2Ptr").unwrap().addr);
    let p1 = e.read32(syms.get("gSaveBlock1Ptr").unwrap().addr);
    let pp = e.read32(syms.get("gPokemonStoragePtr").unwrap().addr);
    let mut sb2 = e.read_bytes(p2, syms.get("gSaveBlock2").unwrap().size);
    let sb1 = e.read_bytes(p1, syms.get("gSaveBlock1").unwrap().size);
    let pc = e.read_bytes(pp, syms.get("gPokemonStorage").unwrap().size);
    sb2[0x13] = button;
    sb2[0x15] = (sb2[0x15] & !1) | (sound & 1);
    // Optional: text speed (0 slow / 1 mid / 2 fast, bits 0-2 of the u16 at 0x14), battle
    // scene off (bit 10) and battle style set (bit 9) (`global.h:338-341`).
    if a.len() >= 10 {
        let mut o = u16::from_le_bytes([sb2[0x14], sb2[0x15]]);
        o = (o & !7) | a[7].parse::<u16>().unwrap();
        o = (o & !(1 << 10)) | (a[8].parse::<u16>().unwrap() << 10);
        o = (o & !(1 << 9)) | (a[9].parse::<u16>().unwrap() << 9);
        sb2[0x14..0x16].copy_from_slice(&o.to_le_bytes());
    }
    std::fs::write(&a[6], build_flash(&sb2, &sb1, &pc, slots)).expect("write");
}

/// Facts about a boot: flash present, save status, the loaded options, the m4a mode bit and
/// the frames at which the title task appears and first reads A.
fn boot_facts(e: &mut Emu, syms: &SymbolTable) -> String {
    let tasks = syms.get("gTasks").unwrap().addr;
    let (mut first, mut ready) = (0u32, 0u32);
    for f in 1..4000u32 {
        e.step(0);
        if let Some(v) = title_ready(e, syms, tasks) {
            if first == 0 {
                first = f;
            }
            if v == 3 * 16 + 1 {
                ready = f;
                break;
            }
        }
    }
    let p2 = e.read32(syms.get("gSaveBlock2Ptr").unwrap().addr);
    let snd = e.read32(0x0300_7FF0);
    format!(
        "flash={} status={} button={} sound={} m4a_mode={:#x} soundcnt_h={:#06x} title_task_frame={first} ready_frame={ready}",
        e.read8(syms.get("gFlashMemoryPresent").unwrap().addr),
        e.read16(syms.get("gSaveFileStatus").unwrap().addr),
        e.read8(p2 + 0x13),
        e.read8(p2 + 0x15) & 1,
        // struct SoundInfo (`gba/m4a_internal.h:185-201`): ident u32, then five u8s, then mode.
        e.read8(snd + 9),
        e.read16(0x0400_0082),
    )
}

/// `cfg <rom> <sym> <save|-> <key> <lo> <hi>`: boot facts on stderr, then for each press frame
/// d in lo..hi (one tap of `key`, A / START / L) `d ready tm1 wild_state` as in `title`.
fn cfg(a: &[String]) {
    let rom = Path::new(&a[0]);
    let syms = SymbolTable::load(Path::new(&a[1])).expect("sym");
    let save = read_save_arg(&a[2]);
    let key = keys::parse(&a[3]).expect("key");
    let (lo, hi): (usize, usize) = (a[4].parse().unwrap(), a[5].parse().unwrap());
    let tasks = syms.get("gTasks").unwrap().addr;
    let tid = syms.get("gTrainerId").unwrap().addr;
    let wild = syms.get("sWildEncounterData").unwrap().addr;
    let cb2 = syms.get("gMain").unwrap().addr + 4;
    let mut e = boot_save(rom, save.as_deref());
    eprintln!("{} {}", a[2], boot_facts(&mut e, &syms));
    let mut e = boot_save(rom, save.as_deref());
    e.idle(lo as u32);
    let mut o = std::io::stdout().lock();
    for d in lo..hi {
        let st = e.save_state().unwrap();
        let ready = title_ready(&mut e, &syms, tasks) == Some(3 * 16 + 1);
        e.step(key);
        let (mut wst, mut tv) = (0u32, 0u16);
        if ready {
            for _ in 0..600 {
                let f = e.read32(cb2);
                if !matches!(syms.covering(f), Some((n, _)) if n == "CB2_TitleScreenRun") {
                    break;
                }
                e.step(0);
            }
            wst = e.read32(wild);
            tv = e.read16(tid);
        }
        writeln!(o, "{d}\t{}\t{tv}\t{wst}", ready as u8).unwrap();
        e.load_state(&st).unwrap();
        e.step(0);
    }
}

/// `newgame <rom> <sym> <save|->`: title A 30 frames after the title reads input, New Game on
/// the main menu (DOWN + A when a save shows CONTINUE first; with no save the menu starts New
/// Game at once, `main_menu.c:306-318`), then one fixed policy to the bedroom: A every other
/// frame, the player name as one letter + START + A, the rival as the first preset (DOWN + A).
/// Prints the frames of each stage and SaveBlock2's text speed / battle scene off / style set
/// on the naming screen (mid Oak speech) and in the bedroom.
fn newgame(a: &[String]) {
    let rom = Path::new(&a[0]);
    let syms = SymbolTable::load(Path::new(&a[1])).expect("sym");
    let save = read_save_arg(&a[2]);
    let obs = Observer::new(syms.clone()).expect("obs");
    let tasks = syms.get("gTasks").unwrap().addr;
    let mut e = boot_save(rom, save.as_deref());
    let mut f = 0u32;
    let step = |e: &mut Emu, f: &mut u32, k: u16| {
        e.step(k);
        *f += 1;
    };
    while title_ready(&mut e, &syms, tasks) != Some(3 * 16 + 1) {
        step(&mut e, &mut f, 0);
    }
    for _ in 0..30 {
        step(&mut e, &mut f, 0);
    }
    step(&mut e, &mut f, keys::A);
    let title_a = f;
    let opts = |e: &mut Emu| {
        let p2 = e.read32(syms.get("gSaveBlock2Ptr").unwrap().addr);
        let o = e.read16(p2 + 0x14);
        format!(
            "text={} scene_off={} style_set={}",
            o & 7,
            (o >> 10) & 1,
            (o >> 9) & 1
        )
    };
    // The main menu.
    let mut ng = 0u32;
    for _ in 0..3000 {
        if obs.callback2_is(&mut e, "CB2_NewGameScene") {
            ng = f;
            break;
        }
        // `Task_HandleMenuInput` reads input once the fade is done (`main_menu.c:410-416`);
        // CONTINUE is row 0 with a save, NEW GAME row 1 (`tCursorPos` = data[1], `:38-39`).
        let fading = e.read8(syms.get("gPaletteFade").unwrap().addr + 7) & 0x80 != 0;
        let menu = (0..16u32).map(|i| tasks + i * 40).find(|&b| {
            e.read8(b + 4) != 0
                && matches!(syms.covering(e.read32(b)), Some((n, _)) if n == "Task_HandleMenuInput")
        });
        match menu {
            Some(b) if !fading => {
                let k = if e.read16(b + 10) == 0 {
                    keys::DOWN
                } else {
                    keys::A
                };
                step(&mut e, &mut f, k);
            }
            _ => step(&mut e, &mut f, 0),
        }
    }
    assert!(ng > 0, "no New Game");
    let mash_until = |e: &mut Emu, f: &mut u32, what: &str, until: &dyn Fn(&mut Emu) -> bool| {
        for i in 0..20000 {
            if until(e) {
                return;
            }
            step(e, f, if i % 2 == 0 { keys::A } else { 0 });
        }
        panic!("timeout: {what}");
    };
    mash_until(&mut e, &mut f, "naming", &|e| {
        obs.callback2_is(e, "CB2_NamingScreen") && obs.naming_screen_accepting_input(e)
    });
    let naming = f;
    let o_naming = opts(&mut e);
    step(&mut e, &mut f, keys::A);
    step(&mut e, &mut f, 0);
    step(&mut e, &mut f, keys::START);
    step(&mut e, &mut f, 0);
    mash_until(&mut e, &mut f, "naming done", &|e| {
        !obs.callback2_is(e, "CB2_NamingScreen")
    });
    mash_until(&mut e, &mut f, "rival menu", &|e| {
        obs.task_active(e, "Task_OakSpeech_HandleRivalNameInput")
    });
    let rival = f;
    for _ in 0..4 {
        step(&mut e, &mut f, 0);
    }
    step(&mut e, &mut f, keys::DOWN);
    step(&mut e, &mut f, 0);
    step(&mut e, &mut f, 0);
    mash_until(&mut e, &mut f, "rival done", &|e| {
        !obs.task_active(e, "Task_OakSpeech_HandleRivalNameInput")
    });
    mash_until(&mut e, &mut f, "bedroom", &|e| {
        obs.callback2_is(e, "CB2_Overworld") && obs.player_can_step(e)
    });
    let bed = f;
    let o_bed = opts(&mut e);
    println!(
        "{}\ttitle_a={title_a}\tnew_game={ng}\tnaming={naming} ({o_naming})\trival_menu={rival}\tbedroom={bed} ({o_bed})\tnew_game_to_bedroom={}",
        a[2].rsplit('/').next().unwrap(),
        bed - ng
    );
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("title") => title(&a[1..]),
        Some("trace") => trace(&a[1..]),
        Some("poke") => poke(&a[1..]),
        Some("boot") => boot_timeline(&a[1..]),
        Some("mksave") => mksave(&a[1..]),
        Some("cfg") => cfg(&a[1..]),
        Some("newgame") => newgame(&a[1..]),
        _ => {
            eprintln!("usage: encounter_seed title|trace ... (see the module doc)");
            std::process::exit(2);
        }
    }
}
