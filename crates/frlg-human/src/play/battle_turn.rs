//! What the battle text of a turn shows, read from battle RAM frame by frame while the turn plays:
//! who moved first, crits, misses, super / not very effective (the playbook's `TurnObs`,
//! `human-run/playbook/DESIGN.md`), and the text itself as the human reads it (`gDisplayedStringBattle`),
//! logged as `battle-text` events so the flags can be checked against the words on screen.
//!
//! The flags live only while their move runs. `HandleAction_UseMove` sets `gBattlerAttacker` from
//! `gBattlerByTurnOrder[gCurrentTurnActionNumber]` and clears `gCritMultiplier` (to 1) and
//! `gMoveResultFlags` (`decompiled/src/battle_main.c:3963-3980`); `HandleAction_ActionFinished` clears the
//! flags again and moves to the next action (`:4453-4466`). So every frame of a move action
//! (`gActionsByTurnOrder[n] == B_ACTION_USE_MOVE`, the script running as `B_ACTION_EXEC_SCRIPT`,
//! `include/battle.h:34,44`, inside `RunTurnActionsFunctions`, `battle_main.c:3704-3724`) is folded into
//! the attacker's side once its "used" line is up: the order the two sides' moves started in, and the flags as
//! `Cmd_critmessage` and `Cmd_resultmessage` print them (`battle_script_commands.c:1870-1881,1930-1952`).
use frlg_emu::{Emu, SymbolTable};

use crate::battle::TurnFacts;

/// `B_ACTION_USE_MOVE`, `B_ACTION_EXEC_SCRIPT` (`decompiled/include/battle.h:34,44`).
const B_ACTION_USE_MOVE: u8 = 0;
const B_ACTION_EXEC_SCRIPT: u8 = 10;
/// `MOVE_RESULT_*` (`decompiled/include/constants/battle.h:195-203`).
const MISSED: u8 = 1 << 0;
const SUPER_EFFECTIVE: u8 = 1 << 1;
const NOT_VERY_EFFECTIVE: u8 = 1 << 2;
const DOESNT_AFFECT_FOE: u8 = 1 << 3;
const FAILED: u8 = 1 << 5;
const NO_EFFECT: u8 = MISSED | DOESNT_AFFECT_FOE | FAILED;
/// `HITMARKER_ATTACKSTRING_PRINTED` (`include/constants/battle.h:163`): set by `Cmd_attackstring` with
/// the "used" line (`battle_script_commands.c:1108-1120`), cleared by `HandleAction_ActionFinished`.
const ATTACKSTRING_PRINTED: u32 = 1 << 10;

#[derive(Clone)]
pub struct TurnRam {
    battle_main_func: u32,
    run_turn_actions: u32,
    current_turn_action_number: u32,
    actions_by_turn_order: u32,
    battler_by_turn_order: u32,
    current_action_func_id: u32,
    battlers_count: u32,
    battler_attacker: u32,
    hit_marker: u32,
    move_result_flags: u32,
    crit_multiplier: u32,
    displayed_string_battle: u32,
}

impl TurnRam {
    pub fn new(syms: &SymbolTable) -> Result<Self, String> {
        let addr = |name: &str| {
            syms.get(name)
                .map(|s| s.addr)
                .ok_or_else(|| format!("{name} is not in the symbol table"))
        };
        Ok(TurnRam {
            battle_main_func: addr("gBattleMainFunc")?,
            run_turn_actions: addr("RunTurnActionsFunctions")?,
            current_turn_action_number: addr("gCurrentTurnActionNumber")?,
            actions_by_turn_order: addr("gActionsByTurnOrder")?,
            battler_by_turn_order: addr("gBattlerByTurnOrder")?,
            current_action_func_id: addr("gCurrentActionFuncId")?,
            battlers_count: addr("gBattlersCount")?,
            battler_attacker: addr("gBattlerAttacker")?,
            hit_marker: addr("gHitMarker")?,
            move_result_flags: addr("gMoveResultFlags")?,
            crit_multiplier: addr("gCritMultiplier")?,
            displayed_string_battle: addr("gDisplayedStringBattle")?,
        })
    }

    /// Fold this frame into `t`: nothing unless a move action is running.
    pub fn sample(&self, emu: &mut Emu, t: &mut TurnFacts) {
        // A Thumb function pointer has bit 0 set.
        if emu.read32(self.battle_main_func) & !1 != self.run_turn_actions & !1 {
            return;
        }
        let n = emu.read8(self.current_turn_action_number);
        if n >= emu.read8(self.battlers_count) || n >= 4 {
            return;
        }
        if emu.read8(self.actions_by_turn_order + n as u32) != B_ACTION_USE_MOVE
            || emu.read8(self.current_action_func_id) != B_ACTION_EXEC_SCRIPT
        {
            return;
        }
        let attacker = emu.read8(self.battler_attacker);
        if attacker != emu.read8(self.battler_by_turn_order + n as u32) {
            return;
        }
        // `GetBattlerSide`: bit 0 of the battler id (`BIT_SIDE`, `include/constants/battle.h:43`).
        let side = (attacker & 1) as usize;
        // The move counts from its "used" line on (a sleeping or fully paralysed mon has none).
        if emu.read32(self.hit_marker) & ATTACKSTRING_PRINTED == 0 {
            return;
        }
        t.start(side);
        let flags = emu.read8(self.move_result_flags);
        let crit = emu.read8(self.crit_multiplier) == 2;
        if flags & NO_EFFECT == 0 {
            t.crit[side] |= crit;
        }
        // The miss line (`Cmd_resultmessage` `:1937`); a "doesn't affect" is not a miss.
        t.missed[side] |= flags & MISSED != 0 && flags & DOESNT_AFFECT_FOE == 0;
        // The effectiveness line: exactly one of the two bits beside a miss (`:1945-1952`).
        let rest = flags & !MISSED;
        if flags & NO_EFFECT == 0 {
            t.super_eff[side] |= rest & (SUPER_EFFECTIVE | NOT_VERY_EFFECTIVE) == SUPER_EFFECTIVE;
            t.not_very[side] |= rest & (SUPER_EFFECTIVE | NOT_VERY_EFFECTIVE) == NOT_VERY_EFFECTIVE;
        }
    }

    /// The battle message box's string (`gDisplayedStringBattle`, 300 bytes; `BufferStringBattle`
    /// fills it and the player's controller prints it, `battle_controller_player.c:2386-2390`).
    pub fn text(&self, emu: &mut Emu) -> String {
        decode(&emu.read_bytes(self.displayed_string_battle, 0x12C))
    }
}

/// A game string in the FRLG charset as the screen shows it (`decompiled/charmap.txt`): letters,
/// digits and punctuation; a line break or a scroll prompt is a space; control codes are skipped
/// (`GetExtCtrlCodeLength`, `src/string_util.c:602-636`, counts the code byte itself).
pub fn decode(b: &[u8]) -> String {
    let mut s = String::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        i += 1;
        match c {
            0xFF => break,
            0xFE | 0xFA | 0xFB | 0x00 => {
                if !s.ends_with(' ') && !s.is_empty() {
                    s.push(' ');
                }
            }
            0xFC => {
                const LEN: [u8; 25] = [
                    1, 2, 2, 2, 4, 2, 2, 1, 2, 1, 1, 3, 2, 2, 2, 1, 3, 2, 2, 2, 2, 1, 1, 1, 1,
                ];
                i += b
                    .get(i)
                    .map_or(1, |&k| LEN.get(k as usize).copied().unwrap_or(1))
                    as usize;
            }
            0xFD => i += 1,
            0xA1..=0xAA => s.push((b'0' + (c - 0xA1)) as char),
            0xBB..=0xD4 => s.push((b'A' + (c - 0xBB)) as char),
            0xD5..=0xEE => s.push((b'a' + (c - 0xD5)) as char),
            0xAB => s.push('!'),
            0xAC => s.push('?'),
            0xAD => s.push('.'),
            0xAE => s.push('-'),
            0xB0 => s.push('…'),
            0xB1 | 0xB2 => s.push('"'),
            0xB3 | 0xB4 => s.push('\''),
            0xB5 => s.push('♂'),
            0xB6 => s.push('♀'),
            0xB8 => s.push(','),
            0xBA => s.push('/'),
            0xF0 => s.push(':'),
            0x1B => s.push('é'),
            0x34 => s.push_str("Lv"),
            0x53 => s.push_str("PK"),
            0x54 => s.push_str("MN"),
            0x5C => s.push('('),
            0x5D => s.push(')'),
            _ => s.push('?'),
        }
    }
    s.trim().to_string()
}

/// What a battle text line says about a turn, for checking [`TurnFacts`] against the screen.
#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    /// "<who> used <X>!": a move of the foe's side ("Foe "/"Wild " prefix, `sText_FoePkmnPrefix`,
    /// `sText_WildPkmnPrefix`, `battle_message.c:413-414`), or of whoever `who` names (our mon, or the
    /// player or a trainer using an item, `sText_PlayerUsedItem` `:462`).
    Used {
        foe: bool,
        who: String,
    },
    Crit,
    Missed {
        foe: bool,
    },
    SuperEffective,
    NotVeryEffective,
    /// "What will <mon> do?": the next action menu, with our mon's name.
    Menu(String),
    Other,
}

/// Classify one line (`battle_message.c`: `sText_AttackerUsedX` `:421`, `sText_CriticalHit` `:313`,
/// `sText_AttackMissed` `:65`, `sText_SuperEffective` / `sText_NotVeryEffective` `:318-319`).
pub fn classify(s: &str) -> Line {
    let foe = s.starts_with("Foe ") || s.starts_with("Wild ");
    if let Some(name) = s
        .strip_prefix("What will ")
        .and_then(|r| r.strip_suffix(" do?"))
    {
        Line::Menu(name.to_string())
    } else if s == "A critical hit!" {
        Line::Crit
    } else if s == "It's super effective!" {
        Line::SuperEffective
    } else if s == "It's not very effective…" {
        Line::NotVeryEffective
    } else if s.ends_with("'s attack missed!") {
        Line::Missed { foe }
    } else if let Some(i) = s.find(" used ") {
        Line::Used {
            foe,
            who: s[..i].to_string(),
        }
    } else {
        Line::Other
    }
}

/// The facts of one turn as its battle text states them: a "used" line of our mon (named by the
/// last "What will <mon> do?") or of the foe opens that side's move, and the crit and effectiveness
/// lines belong to the move whose text came last. The independent check of [`TurnRam::sample`].
pub fn facts_from_text<'a>(lines: impl IntoIterator<Item = &'a str>) -> TurnFacts {
    let mut t = TurnFacts::default();
    let mut cur: Option<usize> = None;
    let mut me = String::new();
    for l in lines {
        match classify(l) {
            Line::Menu(name) => me = name,
            Line::Used { foe, who } => {
                if foe || who == me {
                    let side = foe as usize;
                    t.start(side);
                    cur = Some(side);
                } else {
                    // An item ("RED used POTION!"): no move.
                    cur = None;
                }
            }
            Line::Crit => {
                if let Some(c) = cur {
                    t.crit[c] = true;
                }
            }
            Line::Missed { foe } => t.missed[foe as usize] = true,
            Line::SuperEffective => {
                if let Some(c) = cur {
                    t.super_eff[c] = true;
                }
            }
            Line::NotVeryEffective => {
                if let Some(c) = cur {
                    t.not_very[c] = true;
                }
            }
            Line::Other => {}
        }
    }
    t
}

/// One turn whose RAM facts and battle text disagree.
#[derive(Debug)]
pub struct Mismatch {
    pub frame: u64,
    pub turn: u64,
    pub ram: TurnFacts,
    pub text: TurnFacts,
    pub lines: Vec<String>,
}

/// Check every `turn-facts` event of a decision log against the `battle-text` lines logged since the
/// previous one (`play/battle.rs` `close_turn`). Returns the turns checked and the disagreements.
pub fn check_log(events: &[super::events::Event]) -> (usize, Vec<Mismatch>) {
    let mut lines: Vec<String> = vec![];
    // The last "What will <mon> do?" names our mon for the next turn's text.
    let mut menu: Option<String> = None;
    let (mut n, mut bad) = (0, vec![]);
    for e in events {
        match e.kind.as_str() {
            "battle-text" => lines.push(e.text.clone()),
            "turn-facts" => {
                let num = |k: &str| -> [bool; 2] {
                    let v = &e.nums[k];
                    [
                        v[0].as_bool().unwrap_or(false),
                        v[1].as_bool().unwrap_or(false),
                    ]
                };
                let ord = |i: usize| e.nums["order"][i].as_u64().map(|x| x as u8);
                let ram = TurnFacts {
                    order: [ord(0), ord(1)],
                    crit: num("crit"),
                    missed: num("missed"),
                    super_eff: num("super"),
                    not_very: num("not_very"),
                };
                let seq: Vec<&str> = menu
                    .iter()
                    .map(String::as_str)
                    .chain(lines.iter().map(String::as_str))
                    .collect();
                let text = facts_from_text(seq);
                n += 1;
                if text != ram {
                    bad.push(Mismatch {
                        frame: e.frame,
                        turn: e.nums["turn"].as_u64().unwrap_or(0),
                        ram,
                        text,
                        lines: lines.clone(),
                    });
                }
                if let Some(m) = lines
                    .iter()
                    .rev()
                    .find(|l| matches!(classify(l), Line::Menu(_)))
                {
                    menu = Some(m.clone());
                }
                lines.clear();
            }
            // A new battle: the text before its first menu is the intro.
            "battle" if e.text.contains(" sends out ") => {
                if let Some(m) = lines
                    .iter()
                    .rev()
                    .find(|l| matches!(classify(l), Line::Menu(_)))
                {
                    menu = Some(m.clone());
                }
                lines.clear();
            }
            _ => {}
        }
    }
    (n, bad)
}

/// `frlg-human play-text-check <run dir>...`: [`check_log`] on each run's `events.jsonl`.
pub fn main(args: &[String]) {
    let mut failed = 0;
    for dir in args.iter().skip(1).filter(|a| !a.starts_with("--")) {
        let path = std::path::Path::new(dir).join("events.jsonl");
        let log = match super::events::EventLog::load(&path) {
            Ok(l) => l,
            Err(e) => {
                println!("{}: {e}", path.display());
                failed += 1;
                continue;
            }
        };
        let (n, bad) = check_log(&log.events);
        println!("{dir}: {n} turns checked, {} disagree", bad.len());
        for m in &bad {
            println!(
                "  frame {} turn {}: RAM {:?}\n    text {:?}\n    lines {:?}",
                m.frame, m.turn, m.ram, m.text, m.lines
            );
        }
        failed += bad.len();
    }
    if failed > 0 {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_battle_strings() {
        // "Foe PIDGEY used\nTACKLE!" (`charmap.txt`: F 0xC0, o 0xE3, e 0xD9, space 0x00, ...).
        let mut b = vec![0xC0, 0xE3, 0xD9, 0x00];
        b.extend([
            0xCA, 0xC3, 0xBE, 0xC1, 0xBF, 0xD3, 0x00, 0xE9, 0xE7, 0xD9, 0xD8, 0xFE,
        ]);
        b.extend([0xCE, 0xBB, 0xBD, 0xC5, 0xC6, 0xBF, 0xAB, 0xFF, 0x12]);
        assert_eq!(decode(&b), "Foe PIDGEY used TACKLE!");
        // A sound control code (`{PLAY_SE SE_FLEE}`: FC 0B lo hi) is skipped.
        let b = [0xFC, 0x0B, 0x11, 0x00, 0xC1, 0xE3, 0xE8, 0xFF];
        assert_eq!(decode(&b), "Got");
    }

    /// A played fight sequence (`pbctl-p4s5-fix`: the seed-5 replay of `pbook-p4-s5` from Pewter to
    /// Misty, 2026-11-28): every turn's RAM facts equal what its battle text says, and the log covers
    /// each kind of line on both sides where the run produced one.
    #[test]
    fn played_turns_match_their_battle_text() {
        let events: Vec<crate::play::events::Event> =
            include_str!("testdata/battle-text-p4s5.jsonl")
                .lines()
                .map(|l| serde_json::from_str(l).unwrap())
                .collect();
        let (n, bad) = check_log(&events);
        assert_eq!(n, 94);
        assert!(bad.is_empty(), "{bad:#?}");
        let tf: Vec<&serde_json::Value> = events
            .iter()
            .filter(|e| e.kind == "turn-facts")
            .map(|e| &e.nums)
            .collect();
        let count = |k: &str, side: usize| tf.iter().filter(|n| n[k][side] == true).count();
        assert!(count("crit", 0) > 0 && count("crit", 1) > 0);
        assert!(count("missed", 1) > 0);
        assert!(count("super", 0) > 0);
        assert!(count("not_very", 0) > 0 && count("not_very", 1) > 0);
        let first = tf.iter().filter(|n| n["moved_first"] == true).count();
        assert!(first > 0 && first < tf.len());
    }

    #[test]
    fn text_facts() {
        let t = facts_from_text([
            "What will SQUIRTLE do?",
            "Foe GEODUDE used TACKLE!",
            "A critical hit!",
            "SQUIRTLE used WATER GUN!",
            "It's super effective!",
            "Foe GEODUDE fainted!",
        ]);
        assert_eq!(t.order, [Some(1), Some(0)]);
        assert!(!t.moved_first());
        assert_eq!(t.crit, [false, true]);
        assert_eq!(t.super_eff, [true, false]);
        let t = facts_from_text([
            "What will SQUIRTLE do?",
            "SQUIRTLE used TACKLE!",
            "SQUIRTLE's attack missed!",
        ]);
        assert!(t.moved_first());
        assert_eq!(t.missed, [true, false]);
        // An item turn: the player's "used" line is no move; the foe's move is then first.
        let t = facts_from_text([
            "What will SQUIRTLE do?",
            "LEAF used POTION!",
            "Wild PIDGEY used TACKLE!",
        ]);
        assert_eq!(t.order, [None, Some(0)]);
        assert!(!t.moved_first());
        assert_eq!(
            classify("Wild PIDGEY's attack missed!"),
            Line::Missed { foe: true }
        );
    }
}
