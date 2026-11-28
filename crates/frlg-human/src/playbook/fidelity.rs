//! `frlg-human pbfid <stderr log>...`: the simulator's battles against the emulator's, fight by fight
//! (`human-run/playbook/DESIGN.md`, "Fidelity"). Every trainer battle a played run fought under the
//! playbook logs its starting state (`pbstart`, `play::pbook::start_dump`) and its end (`battle over`) on stderr.
//! For each one, the simulator replays the same fight `--n` times from that state
//! ([`super::simx::replay_fight`]). Output: one JSON line per played fight, with the emulator's outcome
//! and the simulator's distribution from the same state; `human-run/playbook/tools/fidelity.py` groups
//! them by starting checkpoint and compares the rates.
use serde_json::json;

use super::simx::{replay_fight, StartState};
use crate::data::Dex;

/// One played trainer fight: its starting state and what the emulator did.
pub struct Played {
    /// `TRAINER_*`, or `WILD` for a wild battle (then `wild` holds what was met).
    pub trainer: String,
    /// A wild battle: (species, level, section).
    pub wild: Option<(String, u32, String)>,
    pub caught: bool,
    pub balls: u32,
    pub start: StartState,
    pub won: bool,
    pub turns: u32,
    pub hp: i32,
    pub max_hp: i32,
    pub potions: u32,
}

/// One stderr event line, `[  frame] kind            text`: (kind, text).
fn log_line(l: &str) -> Option<(&str, &str)> {
    let rest = l.strip_prefix('[')?;
    let (_, rest) = rest.split_once(']')?;
    let rest = rest.trim_start();
    let (kind, text) = rest.split_once(' ')?;
    Some((kind, text.trim_start()))
}

/// The trainer fights of one played run's stderr log (`frlg-human play ... 2> run.log`). The stderr log,
/// not `events.jsonl`: a dead attempt's event file is cut back to its last checkpoint.
pub fn played_fights(log: &str) -> Vec<Played> {
    let ev: Vec<(&str, &str)> = log.lines().filter_map(log_line).collect();
    let mut out = vec![];
    let mut i = 0;
    // The last "wild SPEAROW Lv8 in section route4: ..." line (`play::pbook::encounter`), which comes
    // right before a wild battle's `pbstart`.
    let mut wild: Option<(String, u32, String)> = None;
    while i < ev.len() {
        if let ("playbook", t) = ev[i] {
            if let Some(rest) = t.strip_prefix("wild ") {
                let w: Vec<&str> = rest.split_whitespace().collect();
                if let (Some(sp), Some(lv), Some(sec)) = (w.first(), w.get(1), w.get(4)) {
                    wild = lv.strip_prefix("Lv").and_then(|l| l.parse().ok()).map(|l| {
                        (
                            format!("SPECIES_{sp}"),
                            l,
                            sec.trim_end_matches(':').to_string(),
                        )
                    });
                }
            }
        }
        let start = match ev[i] {
            ("pbstart", t) => t
                .strip_prefix("battle start state ")
                .and_then(|j| serde_json::from_str::<StartState>(j).ok()),
            _ => None,
        };
        let Some(start) = start else {
            i += 1;
            continue;
        };
        let mut trainer = None;
        let mut potions = 0;
        let mut balls = 0;
        let mut j = i + 1;
        let mut end = None;
        while j < ev.len() && ev[j].0 != "pbstart" {
            let (kind, text) = ev[j];
            if kind == "battle" {
                if let Some((who, _)) = text.split_once(" sends out ") {
                    trainer.get_or_insert_with(|| format!("TRAINER_{who}"));
                }
                if let Some(rest) = text.strip_prefix("battle over: ") {
                    end = Some(rest);
                    break;
                }
            }
            // The action as the controller words it: game names since 2026-12 ("turn 3: Potion
            // (...)", "throw a Poké Ball"), the `Act` debug form before.
            if kind == "playbook"
                && (text.contains("Item(\"ITEM_POTION\")") || text.contains(": Potion ("))
            {
                potions += 1;
            }
            if kind == "playbook" && (text.contains(": Ball(") || text.contains(": throw a ")) {
                balls += 1;
            }
            j += 1;
        }
        // A wild battle: no "sends out" line.
        let this_wild = if trainer.is_none() { wild.take() } else { None };
        let wild_line = this_wild.is_some();
        if this_wild.is_some() {
            trainer = Some("WILD".to_string());
        }
        // "Won after 15 turns (lead 9/59 HP)"
        if let (Some(t), Some(e)) = (trainer, end) {
            let w: Vec<&str> = e.split_whitespace().collect();
            let turns = w.get(2).and_then(|x| x.parse().ok()).unwrap_or(0);
            let (hp, max_hp) = w
                .get(5)
                .and_then(|x| x.split_once('/'))
                .map_or((0, 0), |(a, b)| {
                    (a.parse().unwrap_or(0), b.parse().unwrap_or(0))
                });
            let first = w.first().copied();
            // The old man's catching demo on Route 1 is a scripted wild battle with no player menu
            // (`BATTLE_TYPE_OLD_MAN_TUTORIAL`: three shakes, always caught,
            // `decompiled/src/battle_script_commands.c:9485-9490`): nothing to replay.
            if wild_line && first == Some("Caught") && turns == 0 {
                i = j.max(i + 1);
                continue;
            }
            out.push(Played {
                trainer: t,
                caught: first == Some("Caught"),
                balls,
                wild: this_wild,
                start,
                // A wild battle is "won" when the lead survives it (caught, ran or knocked out).
                won: first == Some("Won") || (wild_line && first.is_some_and(|f| f != "Lost")),
                turns,
                hp,
                max_hp,
                potions,
            });
        }
        i = j.max(i + 1);
    }
    out
}

pub fn cli(args: &[String], dex: &'static Dex) {
    let flag = |n: &str| {
        args.iter()
            .position(|a| a == n)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let pb_path = flag("--playbook").unwrap_or(super::PLAYBOOK_JSON.into());
    let plan_path = flag("--plan").unwrap_or("human-run/plans/2013-death-resets.md".into());
    let n: u64 = flag("--n").map_or(2000, |v| v.parse().unwrap());
    let seed: u64 = flag("--seed").map_or(1, |v| v.parse().unwrap());
    let pb = super::parse(&std::fs::read_to_string(&pb_path).expect("playbook")).expect("playbook");
    let plan = crate::eval::Plan::load(dex, &std::fs::read_to_string(&plan_path).expect("plan"))
        .expect("plan");
    let ctx = plan.ctx();
    let cal: super::simx::Calib = serde_json::from_str(
        &std::fs::read_to_string(flag("--calib").unwrap_or(super::simx::CALIB_JSON.into()))
            .expect("calib"),
    )
    .expect("calib");
    let wild_too = args.iter().any(|a| a == "--wild");
    let skip: Vec<&str> = ["--playbook", "--plan", "--n", "--seed", "--calib"].to_vec();
    let mut dirs = vec![];
    let mut k = 1;
    while k < args.len() {
        if skip.contains(&args[k].as_str()) {
            k += 2;
            continue;
        }
        if args[k] == "--wild" {
            k += 1;
            continue;
        }
        dirs.push(args[k].clone());
        k += 1;
    }
    for d in &dirs {
        let Ok(text) = std::fs::read_to_string(d) else {
            continue;
        };
        for p in played_fights(&text) {
            if let Some((sp, lv, sec)) = &p.wild {
                if !wild_too {
                    continue;
                }
                let sim =
                    super::simx::replay_wild(&pb, dex, &ctx, &cal, &p.start, sp, *lv, sec, n, seed);
                if sim.is_empty() {
                    continue;
                }
                let m = sim.len() as f64;
                let avg = |f: &dyn Fn(&(super::simx::FightOut, super::simx::WildOut)) -> f64| {
                    sim.iter().map(f).sum::<f64>() / m
                };
                let line = json!({
                    "dir": d,
                    "trainer": format!("WILD {} {sec}", sp.trim_start_matches("SPECIES_")),
                    "level": p.start.level,
                    "foe_level": lv,
                    "hp0": p.start.hp,
                    "max_hp0": p.start.max_hp,
                    "potions0": p.start.bag.iter().filter(|(i, _)| i == "ITEM_POTION").map(|x| x.1).sum::<u32>(),
                    "moves0": p.start.moves.iter().map(|(m, _)| m.trim_start_matches("MOVE_")).collect::<Vec<_>>(),
                    "emu": {"won": p.won, "turns": p.turns, "hp": p.hp, "max_hp": p.max_hp, "potions": p.potions,
                            "caught": p.caught, "balls": p.balls},
                    "sim": {
                        "n": sim.len(),
                        "win": avg(&|s| s.0.won as u8 as f64),
                        "turns": avg(&|s| s.0.turns as f64),
                        "turns_won": avg(&|s| s.0.turns as f64),
                        "hp_won": avg(&|s| s.0.hp as f64),
                        "potions": avg(&|s| s.0.potions as f64),
                        "caught": avg(&|s| s.1.caught as u8 as f64),
                        "balls": avg(&|s| s.1.balls as f64),
                    },
                    "notes": [],
                });
                println!("{line}");
                continue;
            }
            let (sim, notes) = replay_fight(&pb, dex, &ctx, &p.start, &p.trainer, n, seed);
            if sim.is_empty() {
                continue;
            }
            let m = sim.len() as f64;
            let wins: Vec<_> = sim.iter().filter(|s| s.won).collect();
            let mean = |f: &dyn Fn(&super::simx::FightOut) -> f64, v: &[&super::simx::FightOut]| {
                if v.is_empty() {
                    f64::NAN
                } else {
                    v.iter().map(|s| f(s)).sum::<f64>() / v.len() as f64
                }
            };
            let all: Vec<_> = sim.iter().collect();
            let line = json!({
                "dir": d,
                "trainer": p.trainer,
                "level": p.start.level,
                "hp0": p.start.hp,
                "max_hp0": p.start.max_hp,
                "potions0": p.start.bag.iter().filter(|(i, _)| i == "ITEM_POTION").map(|x| x.1).sum::<u32>(),
                "moves0": p.start.moves.iter().map(|(m, _)| m.trim_start_matches("MOVE_")).collect::<Vec<_>>(),
                "emu": {"won": p.won, "turns": p.turns, "hp": p.hp, "max_hp": p.max_hp, "potions": p.potions},
                "sim": {
                    "n": sim.len(),
                    "win": wins.len() as f64 / m,
                    "turns": mean(&|s| s.turns as f64, &all),
                    "turns_won": mean(&|s| s.turns as f64, &wins),
                    "hp_won": mean(&|s| s.hp as f64, &wins),
                    "potions": mean(&|s| s.potions as f64, &all),
                },
                "notes": notes,
            });
            println!("{line}");
        }
    }
}
