//! What a run's input log alone does not carry, so a replay from power-on can reproduce it.
//!
//! A played human-run attempt is not inputs only: it may boot with a cartridge save (the options
//! save, `crates/frlg-human/src/play/optsave.rs`) and it may write RAM directly (the playbook's
//! wild seed, `play/early.rs` `poke_wild_seed`). A replay that skips either feeds the same keys to
//! a different game and desyncs within the first menus. Both live in the run directory:
//!
//! - `save.sav`: the flash image attached at power-on (load, then reset, as
//!   `optsave::attach` does);
//! - RAM writes: `pokes.json` (a list of [`Poke`]) if present, else every event in
//!   `events.jsonl` whose `nums.poke` is `{"addr", "bytes"}`. A poke at `frame` is applied after
//!   `frame` frames have been stepped, before the next one.

use std::path::Path;

use frlg_emu::Emu;
use serde::{Deserialize, Serialize};

/// One direct RAM write made during a run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Poke {
    /// Frames stepped since power-on when the write happened.
    pub frame: usize,
    pub addr: u32,
    pub bytes: Vec<u8>,
}

/// The cartridge save and RAM writes of one run directory.
#[derive(Clone, Debug, Default)]
pub struct ReplaySetup {
    pub save: Option<Vec<u8>>,
    pub pokes: Vec<Poke>,
}

impl ReplaySetup {
    /// Read `save.sav` and the pokes from `dir`; a directory with neither is an empty setup.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let save = match std::fs::read(dir.join("save.sav")) {
            Ok(b) => Some(b),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{}: {e}", dir.join("save.sav").display())),
        };
        let pokes_path = dir.join("pokes.json");
        let mut pokes: Vec<Poke> = if pokes_path.exists() {
            let text = std::fs::read_to_string(&pokes_path).map_err(|e| e.to_string())?;
            serde_json::from_str(&text).map_err(|e| format!("{}: {e}", pokes_path.display()))?
        } else {
            pokes_from_events(&dir.join("events.jsonl"))?
        };
        pokes.sort_by_key(|p| p.frame);
        Ok(Self { save, pokes })
    }

    pub fn is_empty(&self) -> bool {
        self.save.is_none() && self.pokes.is_empty()
    }

    /// Attach the save to a core that was just booted and reset, and reset again: the game reads
    /// the flash at boot.
    pub fn attach(&self, emu: &mut Emu) -> Result<(), frlg_emu::EmuError> {
        if let Some(save) = &self.save {
            emu.load_save_bytes(save)?;
            emu.reset();
        }
        Ok(())
    }

    /// Apply every poke due before stepping frame `index` (0-based since power-on).
    pub fn apply(&self, emu: &mut Emu, index: usize) {
        let start = self.pokes.partition_point(|p| p.frame < index);
        for p in self.pokes[start..].iter().take_while(|p| p.frame == index) {
            for (i, b) in p.bytes.iter().enumerate() {
                emu.write8(p.addr + i as u32, *b);
            }
        }
    }
}

/// Every `nums.poke` in an event log, in order. A missing file has none.
fn pokes_from_events(path: &Path) -> Result<Vec<Poke>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let v: serde_json::Value =
            serde_json::from_str(line).map_err(|e| format!("{}: {e}", path.display()))?;
        let Some(poke) = v.get("nums").and_then(|n| n.get("poke")) else {
            continue;
        };
        let frame = v["frame"].as_u64().ok_or("poke event without a frame")? as usize;
        let addr = poke["addr"].as_u64().ok_or("poke without an addr")? as u32;
        let bytes = poke["bytes"]
            .as_array()
            .ok_or("poke without bytes")?
            .iter()
            .map(|b| b.as_u64().map(|b| b as u8).ok_or("poke byte not a number"))
            .collect::<Result<Vec<u8>, _>>()?;
        out.push(Poke { frame, addr, bytes });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pokes_come_from_events_in_frame_order() {
        let dir = std::env::temp_dir().join(format!("frlg-replay-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("events.jsonl"),
            "{\"frame\":10,\"kind\":\"playbook\",\"nums\":{\"poke\":{\"addr\":33554432,\"bytes\":[1,2]}}}\n\
             {\"frame\":5,\"kind\":\"split\",\"nums\":{}}\n\
             {\"frame\":3,\"kind\":\"playbook\",\"nums\":{\"poke\":{\"addr\":4,\"bytes\":[9]}}}\n",
        )
        .unwrap();
        let s = ReplaySetup::load(&dir).unwrap();
        assert!(s.save.is_none());
        assert_eq!(
            s.pokes,
            vec![
                Poke {
                    frame: 3,
                    addr: 4,
                    bytes: vec![9]
                },
                Poke {
                    frame: 10,
                    addr: 0x0200_0000,
                    bytes: vec![1, 2]
                },
            ]
        );
    }
}
