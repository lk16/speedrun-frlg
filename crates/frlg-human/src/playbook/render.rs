//! `playbook.md` and `playbook-notes.md` from `playbook.json`. Generated, never edited by hand
//! (`tests::md_is_current` fails when either committed file is stale; regenerate with
//! `frlg-human playbook-render`).
//!
//! `playbook.md` is what the runner does: setup, then one compact section per stretch, with the damage
//! facts. Rules the current parameters switch off are left out and the rest are simplified
//! ([`super::simplify`], checked against the engine); a heal rule every battle of a section (or every
//! foe of a trainer) starts with is said once. `playbook-notes.md` holds the why: the JSON's notes,
//! citations and simulator numbers, keyed by section and rule, the rules that are off, and the
//! parameters.
use std::fmt::Write as _;

use crate::data::{Area, Dex};

use super::engine::Engine;
use super::facts;
use super::schema::{
    Act, CatchPlan, Cond, EncAct, EncRule, Num, Playbook, Rule, Section, TrainerPlan,
};
use super::simplify::{is_false, is_true, Ctx, Domain};

/// The notes companion, next to `playbook.md`.
pub const NOTES_MD: &str = "human-run/playbook/playbook-notes.md";

/// `SPECIES_NIDORAN_F` -> "Nidoran F", `MOVE_WATER_GUN` -> "Water Gun", `ITEM_POKE_BALL` -> "Poke Ball".
pub fn pretty(name: &str) -> String {
    let s = ["SPECIES_", "MOVE_", "ITEM_", "TRAINER_", "MAP_"]
        .iter()
        .find_map(|p| name.strip_prefix(p))
        .unwrap_or(name);
    s.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            let f = c.next().unwrap().to_ascii_uppercase();
            f.to_string() + &c.as_str().to_ascii_lowercase()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The name the game shows for a decomp identifier, in title case: "Water Gun", "Potion", "Poké Ball",
/// "Nidoran♀", "Swimmer Luis", "Mt. Moon 1F". Unknown prefixes fall back to [`pretty`].
pub fn game_name(id: &str) -> String {
    if id.starts_with("TRAINER_RIVAL_OAKS_LAB") {
        return "Rival".into();
    }
    let p = pretty(id);
    let p = match p.as_str() {
        "Nidoran F" => "Nidoran♀".to_string(),
        "Nidoran M" => "Nidoran♂".to_string(),
        _ => p
            .replace("Poke Ball", "Poké Ball")
            .replace("Pokemon", "Pokémon"),
    };
    if id.starts_with("TRAINER_") {
        // The class's gender is not part of its name ("SWIMMER" Luis, `trainers.h`).
        return p
            .split(' ')
            .filter(|w| *w != "Male" && *w != "Female")
            .collect::<Vec<_>>()
            .join(" ");
    }
    if id.starts_with("MAP_") {
        let p = p.replace("Mt Moon", "Mt. Moon");
        // "Mt. Moon 1f" -> "Mt. Moon 1F", "B2f" -> "B2F".
        return p
            .split(' ')
            .map(|w| {
                let digits = w.find(|c: char| c.is_ascii_digit());
                if w.len() <= 3 && w.ends_with('f') && digits.is_some() {
                    w.to_ascii_uppercase()
                } else if let Some(i) = digits.filter(|&i| i > 1) {
                    // "Route3" -> "Route 3".
                    format!("{} {}", &w[..i], &w[i..])
                } else {
                    w.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    p
}

/// An action in the game's words, for the controller's decision log and the review video ("Water
/// Gun", "Potion", "throw a Poké Ball"); the log's `nums.action` keeps the identifier form.
pub fn act_label(e: &Engine, a: &Act) -> String {
    match a {
        Act::Move(m) | Act::Item(m) => game_name(m),
        Act::Ball(b) => format!("throw a {}", game_name(b)),
        Act::Switch(n) => format!("switch to slot {n}"),
        Act::SwitchTo(sp) => format!("switch to {}", game_name(sp)),
        Act::Run => "run".into(),
        Act::Repeat => "repeat the last move".into(),
        Act::Reset(r) => format!("reset ({r})"),
        Act::PoisonWalk(n) => format!("walk poisoned down to {} HP", e.num(n)),
    }
}

/// A route-choice name (`mt-moon-center`) as a place: "Mt. Moon Center".
fn branch_name(name: &str) -> String {
    name.split('-')
        .map(|w| match w {
            "mt" => "Mt.".to_string(),
            w => {
                let mut c = w.chars();
                c.next()
                    .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                    .unwrap_or_default()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn mmss(s: f64) -> String {
    let s = s.round() as i64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The free text of a note that stays in `playbook.md`: its first sentence without parentheses, when
/// that is short (an instruction such as "Repel on."); the whole note goes to the notes file.
fn lead(note: &str) -> Option<String> {
    let mut s = note.to_string();
    // Innermost parentheses first, with the space before them.
    while let Some(close) = s.find(')') {
        let Some(open) = s[..close].rfind('(') else {
            break;
        };
        let from = if s[..open].ends_with(' ') {
            open - 1
        } else {
            open
        };
        s.replace_range(from..=close, "");
    }
    // The first sentence; "Mt. Moon", "S.S. Anne", "Lt. Surge" do not end one.
    let abbrev = ["Mt.", "S.S.", "Lt.", "Mr.", "Dept.", "Co.", "No."];
    let first = match s
        .match_indices(". ")
        .map(|(i, _)| i)
        .find(|&i| !abbrev.iter().any(|a| s[..=i].ends_with(a)))
    {
        Some(i) => &s[..=i],
        None => s.as_str(),
    };
    let first = first.trim();
    // Evidence ("Main97 enters Liam at 4-6 HP ...") is the why: notes only.
    (first.len() <= 100 && !first.is_empty() && !first.contains("Main97"))
        .then(|| first.to_string())
}

/// The parameters a condition or number reads, as "name = value" (for the notes).
fn params_of(e: &Engine, c: &Cond, out: &mut Vec<String>) {
    let mut num = |n: &Num| {
        if let Num::Param { param } = n {
            let s = format!("`{param}` = {}", e.num(n));
            if !out.contains(&s) {
                out.push(s);
            }
        }
    };
    match c {
        Cond::All(v) | Cond::Any(v) => {
            for c in v {
                params_of(e, c, out);
            }
        }
        Cond::Not(c) => params_of(e, c, out),
        Cond::HpLe(n)
        | Cond::HpGe(n)
        | Cond::HpFracLe(n)
        | Cond::HpFracGe(n)
        | Cond::FoeBarLe(n)
        | Cond::FoeBarGt(n)
        | Cond::FoeTurnLt(n)
        | Cond::TimerGe(n)
        | Cond::TimerLe(n)
        | Cond::LevelGe(n)
        | Cond::LevelLe(n) => num(n),
        Cond::StatGe { v, .. } | Cond::IvGe { v, .. } => num(v),
        _ => {}
    }
}

/// A condition with every "1+ `item`" left out (a rule that uses the item says it already).
fn without_have(c: &Cond, item: &str) -> Cond {
    match c {
        Cond::HaveGe { item: i, n: 1 } if i == item => Cond::Always,
        Cond::All(v) => {
            let v: Vec<Cond> = v
                .iter()
                .map(|c| without_have(c, item))
                .filter(|c| !is_true(c))
                .collect();
            match v.len() {
                0 => Cond::Always,
                1 => v.into_iter().next().unwrap(),
                _ => Cond::All(v),
            }
        }
        c => c.clone(),
    }
}

struct R<'a> {
    e: Engine<'a>,
    dex: &'a Dex,
    d: Domain,
    starter: usize,
    lg: bool,
}

struct FactCtx {
    level: u32,
    badges: u8,
    foe: crate::data::PartyMon,
    torrent: bool,
}

impl R<'_> {
    /// The same rule as the runner reads it (two parameters with one value are one rule).
    fn same(&self, a: &Rule, b: &Rule) -> bool {
        self.rule(a, None).1 == self.rule(b, None).1
    }

    fn num(&self, n: &Num) -> String {
        let v = self.e.num(n);
        if v.fract() == 0.0 {
            format!("{v:.0}")
        } else {
            format!("{v}")
        }
    }

    fn pct(&self, n: &Num) -> String {
        format!("{:.0} %", self.e.num(n) * 100.0)
    }

    /// A condition in the runner's words. It renders what it is given; callers simplify first.
    fn cond(&self, c: &Cond) -> String {
        match c {
            Cond::Always => "always".into(),
            Cond::All(v) => v
                .iter()
                .filter(|c| !is_true(c))
                .map(|c| self.cond(c))
                .collect::<Vec<_>>()
                .join(" and "),
            Cond::Any(v) if v.is_empty() => "never".into(),
            Cond::Any(v) => format!(
                "({})",
                v.iter()
                    .map(|c| self.cond(c))
                    .collect::<Vec<_>>()
                    .join(" or ")
            ),
            Cond::Not(c) => match c.as_ref() {
                Cond::Torrent => "not in Torrent".into(),
                Cond::Status(s) if s == "poison" => "not poisoned".into(),
                Cond::Status(s) => format!("not {s}"),
                Cond::Owned(s) => format!("no {} yet", game_name(s)),
                Cond::HaveGe { item, n: 1 } => format!("no {}", game_name(item)),
                Cond::FoeTurnGe(1) => "its first turn".into(),
                Cond::FoeLevelGe(l) if *l > 0 => format!("foe Lv <= {}", l - 1),
                Cond::LevelGe(n) => format!("Lv <= {}", self.e.num(n) - 1.0),
                Cond::LevelLe(n) => format!("Lv >= {}", self.e.num(n) + 1.0),
                Cond::MovedFirst => "it moved first last turn".into(),
                c => format!("not ({})", self.cond(c)),
            },
            Cond::HpLe(n) => format!("HP <= {}", self.num(n)),
            Cond::HpGe(n) => format!("HP >= {}", self.num(n)),
            Cond::HpFracLe(n) => format!("HP <= {}", self.pct(n)),
            Cond::HpFracGe(n) => format!("HP >= {}", self.pct(n)),
            Cond::Torrent => "in Torrent".into(),
            Cond::Status(s) if s == "poison" => "poisoned".into(),
            Cond::Status(s) => s.clone(),
            Cond::FoeBarLe(n) => format!("its bar <= {}", self.pct(n)),
            Cond::FoeBarGt(n) => format!("its bar > {}", self.pct(n)),
            Cond::FoeColor(c) => format!("its bar {c}"),
            Cond::FoeStatus(s) => format!("foe {s}"),
            Cond::FoeLevelGe(l) => format!("foe Lv >= {l}"),
            Cond::FoeTurnGe(t) => format!("foe out {t}+ turns"),
            Cond::FoeTurnLt(n) => match self.e.num(n) as u32 {
                1 => "its first turn".into(),
                k => format!("its first {k} turns"),
            },
            Cond::FoeUsed(m) => format!("it used {}", game_name(m)),
            Cond::MovedFirst => "we moved first last turn".into(),
            Cond::CritTaken => "after its crit".into(),
            Cond::CritDealt => "after our crit".into(),
            Cond::Missed => "after our move missed".into(),
            Cond::FoeMissed => "after its move missed".into(),
            Cond::SuperEffective => "after \"super effective\" on our move".into(),
            Cond::NotVeryEffective => "after \"not very effective\" on our move".into(),
            Cond::FoeSuperEffective => "after \"super effective\" on its move".into(),
            Cond::FoeNotVeryEffective => "after \"not very effective\" on its move".into(),
            Cond::HaveGe { item, n } => format!("{n}+ {}", game_name(item)),
            Cond::Owned(s) => format!("{} owned", game_name(s)),
            Cond::PartyAlive(s) => format!("{} not fainted", game_name(s)),
            Cond::TimerGe(n) => format!("timer >= {}", mmss(self.e.num(n))),
            Cond::TimerLe(n) => format!("timer <= {}", mmss(self.e.num(n))),
            Cond::LevelGe(n) => format!("Lv >= {}", self.num(n)),
            Cond::LevelLe(n) => format!("Lv <= {}", self.num(n)),
            Cond::StatGe { stat, v } => format!("{} >= {}", stat_label(stat), self.num(v)),
            Cond::IvGe { stat, v } => format!("{} IV >= {}", stat_label(stat), self.num(v)),
            Cond::Nature(v) => v.join("/"),
            Cond::PpLe { mv, n } => format!("{} PP <= {n}", game_name(mv)),
            Cond::StageGe { stat, n } => format!("{} stage >= {n:+}", stat_label(stat)),
            Cond::StageLe { stat, n } => format!("{} stage <= {n:+}", stat_label(stat)),
            Cond::FoeStageGe { stat, n } => format!("its {} stage >= {n:+}", stat_label(stat)),
            Cond::Trainer(t) => game_name(t),
            Cond::Lost(t) => format!("lost to {}", game_name(t)),
        }
    }

    /// An action with its damage fact against `f`'s foe.
    fn act(&self, a: &Act, f: Option<&FactCtx>, torrent_rule: bool) -> String {
        match a {
            Act::Move(m) => {
                let mut s = game_name(m);
                if let (Some(f), Some(&mv)) = (f, self.dex.move_index(m)) {
                    let target = &self.e.pb.setup.starter;
                    let ko = if f.torrent || torrent_rule {
                        // The rule already says "in Torrent".
                        facts::ko_fact(
                            self.dex,
                            target,
                            self.starter,
                            f.level,
                            f.badges,
                            mv,
                            &f.foe,
                            true,
                        )
                        .replace(" in Torrent", "")
                    } else {
                        facts::ko_fact_both(
                            self.dex,
                            target,
                            self.starter,
                            f.level,
                            f.badges,
                            mv,
                            &f.foe,
                        )
                    };
                    if !ko.is_empty() {
                        s.push_str(&format!(" ({ko})"));
                    }
                }
                s
            }
            Act::Item(i) => game_name(i),
            Act::Ball(b) => format!("throw a {}", game_name(b)),
            Act::Switch(n) => format!("switch to slot {n}"),
            Act::SwitchTo(sp) => format!("switch to {}", game_name(sp)),
            Act::Run => "run".into(),
            Act::Repeat => "repeat the last move".into(),
            Act::Reset(_) => "reset".into(),
            Act::PoisonWalk(_) if self.d.noop(&self.e, a) => "nothing (stay poisoned)".into(),
            Act::PoisonWalk(n) => format!("walk down to {} HP", self.num(n)),
        }
    }

    /// One rule: "A" when it always applies, else "if C: A" (a rule using an item drops "1+ item").
    fn rule(&self, r: &Rule, f: Option<&FactCtx>) -> (bool, String) {
        let a = self.act(&r.then, f, mentions_torrent(&r.when));
        let when = match &r.then {
            Act::Item(i) => without_have(&r.when, i),
            _ => r.when.clone(),
        };
        if is_true(&when) {
            (true, a)
        } else {
            (false, format!("if {}: {a}", self.cond(&when)))
        }
    }

    /// A simplified rule list on one line: "if A: x; if B: y; else z" (or just "z"). Nothing matches:
    /// the engine repeats the last move (`fallback`).
    fn line(&self, rules: &[Rule], f: Option<&FactCtx>, fallback: Option<&str>) -> String {
        let mut parts: Vec<String> = vec![];
        let mut closed = false;
        for r in rules {
            let (always, s) = self.rule(r, f);
            if always {
                parts.push(if parts.is_empty() {
                    s
                } else {
                    format!("else {s}")
                });
                closed = true;
                break;
            }
            parts.push(s);
        }
        if let (false, Some(fb)) = (closed, fallback) {
            parts.push(if parts.is_empty() {
                fb.to_string()
            } else {
                format!("else {fb}")
            });
        }
        parts.join("; ")
    }

    /// The same rules as a short tree (hard fights with three or more live rules).
    fn tree(&self, out: &mut String, indent: &str, rules: &[Rule], f: Option<&FactCtx>) {
        for (i, r) in rules.iter().enumerate() {
            let (always, s) = self.rule(r, f);
            let s = if always && i > 0 {
                format!("else: {s}")
            } else {
                s
            };
            let _ = writeln!(out, "{indent}- {s}");
        }
    }

    /// The text of a rule as the JSON has it (for the notes: rules that are off).
    fn raw_rule(&self, r: &Rule) -> String {
        let a = self.act(&r.then, None, false);
        if is_true(&r.when) {
            a
        } else {
            format!("if {}: {a}", self.cond(&r.when))
        }
    }

    /// Notes on a rule list: each kept rule's note, and each rule that is off with its parameters.
    fn rule_notes(&self, n: &mut Vec<String>, at: &str, rules: &[Rule], ctx: Ctx) {
        let kept = self.d.rules_idx(&self.e, rules, ctx);
        for (i, r) in rules.iter().enumerate() {
            match kept.iter().find(|(k, _)| *k == i) {
                Some((_, s)) if !r.note.is_empty() => {
                    n.push(rule_note(at, &self.rule(s, None).1, &r.note));
                }
                Some(_) => {}
                None => {
                    let mut p = vec![];
                    params_of(&self.e, &r.when, &mut p);
                    let why = if is_false(&self.d.cond(&self.e, &r.when, ctx)) {
                        "off (never applies)"
                    } else {
                        "never reached (an earlier rule covers it)"
                    };
                    let p = if p.is_empty() {
                        String::new()
                    } else {
                        format!(", {}", p.join(", "))
                    };
                    let note = if r.note.is_empty() {
                        String::new()
                    } else {
                        format!(" ({})", r.note)
                    };
                    n.push(rule_note(at, &self.raw_rule(r), &format!("{why}{p}{note}")));
                }
            }
        }
    }

    fn fact_ctx(
        &self,
        t: &TrainerPlan,
        badges: u8,
        foe: &crate::data::PartyMon,
    ) -> Option<FactCtx> {
        t.level.map(|level| FactCtx {
            level,
            badges,
            foe: foe.clone(),
            torrent: t.torrent,
        })
    }

    /// "[faster; Tackle <= 7, crit 14]": who moves first, and its hardest hit on the weakest
    /// accepted starter (more HP than the first number survives any non-crit hit).
    fn foe_facts(&self, f: &FactCtx) -> String {
        let target = &self.e.pb.setup.starter;
        let speed = facts::speed_fact(self.dex, target, self.starter, f.level, f.badges, &f.foe)
            .replace("outspeeds", "faster");
        let hit = facts::worst_hit(self.dex, target, self.starter, f.level, f.badges, &f.foe)
            .map(|(mv, hi, crit)| format!("{} <= {hi}, crit {crit}", game_name(&mv)))
            .unwrap_or_default();
        let s: Vec<String> = [speed, hit].into_iter().filter(|s| !s.is_empty()).collect();
        if s.is_empty() {
            String::new()
        } else {
            format!(" [{}]", s.join("; "))
        }
    }

    /// A trainer's per-mon rules (simplified) in party order, with the foe.
    fn mon_rules(&self, t: &TrainerPlan) -> Vec<(crate::data::PartyMon, Vec<Rule>)> {
        let fight = self.dex.fight(&t.trainer);
        fight
            .full
            .iter()
            .map(|m| {
                let sp = &self.dex.species[m.species].name;
                let rules = t
                    .mons
                    .iter()
                    .find(|p| p.species == *sp || p.species == "*")
                    .map(|p| p.rules.as_slice())
                    .unwrap_or(t.default.as_slice());
                (m.clone(), self.d.rules(&self.e, rules, Ctx::Battle))
            })
            .collect()
    }

    /// Is this optional trainer fought? `Some(cond)` with the simplified condition (true: always).
    fn fought(&self, t: &TrainerPlan) -> Cond {
        match (&t.optional, &t.fight_if) {
            (true, Some(c)) => self.d.cond(&self.e, c, Ctx::Field),
            _ => Cond::Always,
        }
    }

    fn trainer(
        &self,
        out: &mut String,
        n: &mut Vec<String>,
        t: &TrainerPlan,
        badges: u8,
        hoist: Option<&Rule>,
    ) {
        let name = game_name(&t.trainer);
        let fight = self.fought(t);
        let mut tn: Vec<String> = vec![];
        if !t.note.is_empty() {
            tn.push(format!("{name}: {}", t.note));
        }
        if is_false(&fight) {
            let _ = writeln!(out, "- Skip {name}.");
            let mut p = vec![];
            if let Some(c) = &t.fight_if {
                params_of(&self.e, c, &mut p);
                n.push(format!(
                    "{name}: skipped (optional, fought `if {}`, {})",
                    self.cond(c),
                    p.join(", ")
                ));
            }
            n.extend(tn);
            return;
        }
        let mut mons = self.mon_rules(t);
        if let Some(h) = hoist {
            for (_, r) in &mut mons {
                if r.first().is_some_and(|x| self.same(x, h)) {
                    r.remove(0);
                }
            }
        }
        // A heal rule every foe of this trainer starts with: said once.
        let own = mons
            .first()
            .and_then(|(_, r)| r.first().cloned())
            .filter(|h| {
                mons.len() > 1
                    && matches!(h.then, Act::Item(_))
                    && mons
                        .iter()
                        .all(|(_, r)| r.len() >= 2 && self.same(&r[0], h))
            });
        if own.is_some() {
            for (_, r) in &mut mons {
                r.remove(0);
            }
        }
        let mut head = format!("- **{name}**");
        if let Some(l) = t.level {
            head.push_str(&format!(
                " (you Lv {l}{})",
                if t.torrent { ", in Torrent" } else { "" }
            ));
        }
        if !is_true(&fight) {
            head.push_str(&format!(", only if {}", self.cond(&fight)));
        }
        let pre = self.d.rules(&self.e, &t.pre, Ctx::Field);
        let mut tail: Vec<String> = vec![];
        if !pre.is_empty() {
            tail.push(format!("Before: {}.", self.line(&pre, None, None)));
        }
        if let Some(h) = &own {
            tail.push(format!("In battle, first: {}.", self.rule(h, None).1));
        }
        let head = if tail.is_empty() {
            head
        } else {
            format!("{head}. {}", tail.join(" "))
        };
        let lines: Vec<(String, &Vec<Rule>, Option<FactCtx>)> = mons
            .iter()
            .map(|(m, rules)| {
                let f = self.fact_ctx(t, badges, m);
                let label = format!(
                    "{} Lv {}{}",
                    game_name(&self.dex.species[m.species].name),
                    m.level,
                    f.as_ref().map(|f| self.foe_facts(f)).unwrap_or_default()
                );
                (label, rules, f)
            })
            .collect();
        let expand = |rules: &Vec<Rule>| t.tree && rules.len() > 2;
        match lines.as_slice() {
            // One foe: on the trainer's line.
            [(label, rules, f)] if !expand(rules) => {
                let sep = if tail.is_empty() { ":" } else { "" };
                let _ = writeln!(
                    out,
                    "{head}{sep} {label}: {}",
                    self.line(rules, f.as_ref(), Some("repeat the last move"))
                );
            }
            _ => {
                let _ = writeln!(out, "{head}");
                for (label, rules, f) in &lines {
                    if expand(rules) {
                        let _ = writeln!(out, "  - {label}:");
                        self.tree(out, "    ", rules, f.as_ref());
                    } else {
                        let _ = writeln!(
                            out,
                            "  - {label}: {}",
                            self.line(rules, f.as_ref(), Some("repeat the last move"))
                        );
                    }
                }
            }
        }
        // Notes: the trainer's, the pre rules', each mon's.
        n.extend(tn);
        self.rule_notes(n, &format!("{name}, before"), &t.pre, Ctx::Field);
        let fight = self.dex.fight(&t.trainer);
        let mut seen: Vec<&str> = vec![];
        for m in &fight.full {
            let sp = &self.dex.species[m.species].name;
            if seen.contains(&sp.as_str()) {
                continue;
            }
            seen.push(sp);
            let rules = t
                .mons
                .iter()
                .find(|p| p.species == *sp || p.species == "*")
                .map(|p| p.rules.as_slice())
                .unwrap_or(t.default.as_slice());
            self.rule_notes(n, &format!("{name}, {}", game_name(sp)), rules, Ctx::Battle);
        }
    }

    fn catch_text(&self, c: &CatchPlan, hoist: Option<&Rule>) -> String {
        let mut rules = c.rules.clone();
        if hoist.is_some_and(|h| rules.first().is_some_and(|r| self.same(r, h))) {
            rules.remove(0);
        }
        let mut steps: Vec<String> = vec![];
        if !rules.is_empty() {
            steps.push(self.line(&rules, None, None));
        }
        let balls = format!("up to {} {}s", self.num(&c.max_balls), game_name(&c.ball));
        match &c.weaken {
            Some(w) if self.e.num(&c.throw_below) < 1.0 => steps.push(format!(
                "{} while its bar is above {}, then {balls}",
                game_name(w),
                self.pct(&c.throw_below)
            )),
            _ => steps.push(balls),
        }
        format!("catch it ({})", steps.join("; "))
    }

    /// One species' simplified encounter chain as text ("run" when nothing else can happen).
    fn enc_text(&self, chain: &[EncRule], hoist: Option<&Rule>) -> String {
        let mut parts: Vec<String> = vec![];
        let mut closed = false;
        for r in chain {
            let a = match &r.act {
                EncAct::Run => "run".to_string(),
                EncAct::Fight { rules } => {
                    let mut rules = rules.clone();
                    if hoist.is_some_and(|h| {
                        rules.first().is_some_and(|r| self.same(r, h)) && rules.len() > 1
                    }) {
                        rules.remove(0);
                    }
                    match rules.len() {
                        0 => "fight".to_string(),
                        1 if is_true(&rules[0].when) => self.act(&rules[0].then, None, false),
                        _ => format!(
                            "fight ({})",
                            self.line(&rules, None, Some("repeat the last move"))
                        ),
                    }
                }
                EncAct::Catch(c) => self.catch_text(c, hoist),
            };
            if let EncAct::Catch(_) = r.act {
                // A catch applies only while none is owned (`Engine::encounter`).
                let c = if is_true(&r.when) {
                    "none owned".to_string()
                } else {
                    format!("{} and none owned", self.cond(&r.when))
                };
                parts.push(format!("if {c}: {a}"));
                continue;
            }
            if is_true(&r.when) {
                parts.push(if parts.is_empty() {
                    a
                } else {
                    format!("else {a}")
                });
                closed = true;
                break;
            }
            parts.push(format!("if {}: {a}", self.cond(&r.when)));
        }
        if parts.is_empty() {
            return "run".into();
        }
        if !closed {
            parts.push("else run".into());
        }
        parts.join("; ")
    }

    /// The battle rule lists of a section that the runner can meet (fought trainers' foes and live
    /// wild fights), simplified.
    fn battle_lists(&self, sec: &Section) -> (Vec<Vec<Rule>>, usize) {
        let mut v = vec![];
        let mut sources = 0;
        for t in &sec.trainers {
            if !is_false(&self.fought(t)) {
                v.extend(self.mon_rules(t).into_iter().map(|(_, r)| r));
                sources += 1;
            }
        }
        let trainers = v.len();
        for site in &sec.sites {
            if let Some((_, slots, _)) = self.dex.area(site, Area::Land, self.lg, "none") {
                for s in slots {
                    let name = &self.dex.species[s.species].name;
                    for r in self.d.encounters(&self.e, &sec.encounters, name) {
                        if let EncAct::Fight { rules } = r.act {
                            if !v.contains(&rules) {
                                v.push(rules);
                            }
                        }
                    }
                }
            }
        }
        if v.len() > trainers {
            sources += 1;
        }
        (v, sources)
    }

    /// A heal rule every battle of the section starts with, when the section has two or more
    /// fights (trainers, or the wild): said once at the top of the section.
    fn section_hoist(&self, sec: &Section) -> Option<Rule> {
        let (lists, sources) = self.battle_lists(sec);
        let h = lists.first()?.first()?.clone();
        (sources >= 2
            && matches!(h.then, Act::Item(_))
            && lists.iter().all(|r| r.len() >= 2 && self.same(&r[0], &h)))
        .then_some(h)
    }

    fn encounters(
        &self,
        out: &mut String,
        n: &mut Vec<String>,
        sec: &Section,
        hoist: Option<&Rule>,
    ) {
        // Per site: species by total slot weight (`wild_encounters.json` `encounter_rates`
        // 20/20/10/10/10/10/5/5/4/4/1/1), grouped by their action.
        type Group = (String, Vec<(usize, u32, u32, u32)>);
        let mut sites: Vec<(String, u32, Vec<Group>)> = vec![];
        for site in &sec.sites {
            let Some((rate, slots, weights)) = self.dex.area(site, Area::Land, self.lg, "none")
            else {
                continue;
            };
            let mut agg: Vec<(usize, u32, u32, u32)> = vec![];
            for (s, w) in slots.iter().zip(&weights) {
                match agg.iter_mut().find(|a| a.0 == s.species) {
                    Some(a) => {
                        a.1 += w;
                        a.2 = a.2.min(s.min);
                        a.3 = a.3.max(s.max);
                    }
                    None => agg.push((s.species, *w, s.min, s.max)),
                }
            }
            agg.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            let mut groups: Vec<Group> = vec![];
            for a in agg {
                let name = &self.dex.species[a.0].name;
                let chain = self.d.encounters(&self.e, &sec.encounters, name);
                let ruled = sec
                    .encounters
                    .iter()
                    .any(|r| r.species == "*" || &r.species == name);
                let text = if sec.controller_fallback && !ruled {
                    "as the controller plays it".to_string()
                } else {
                    self.enc_text(&chain, hoist)
                };
                match groups.iter_mut().find(|g| g.0 == text) {
                    Some(g) => g.1.push(a),
                    None => groups.push((text, vec![a])),
                }
            }
            sites.push((game_name(site), rate, groups));
        }
        if sites.is_empty() {
            return;
        }
        let names = |g: &Group, levels: bool| -> String {
            g.1.iter()
                .map(|(sp, w, lo, hi)| {
                    let lv = match (levels, lo == hi) {
                        (false, _) => String::new(),
                        (true, true) => format!(" Lv {lo}"),
                        (true, false) => format!(" Lv {lo}-{hi}"),
                    };
                    format!("{} {w} %{lv}", game_name(&self.dex.species[*sp].name))
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        if sites.iter().all(|s| s.2.len() == 1 && s.2[0].0 == "run") {
            let list: Vec<&str> = sites.iter().map(|s| s.0.as_str()).collect();
            let _ = writeln!(out, "- Wild ({}): run from everything.", list.join(", "));
        } else {
            for (site, _, groups) in &sites {
                if groups.len() == 1 && groups[0].0 == "run" {
                    let _ = writeln!(out, "- Wild, {site}: run from everything.");
                    continue;
                }
                let _ = writeln!(out, "- Wild, {site}:");
                for g in groups {
                    if g.0 == "run" {
                        let _ = writeln!(out, "  - run: {}", names(g, false));
                    } else {
                        let _ = writeln!(out, "  - {}: {}", names(g, true), g.0);
                    }
                }
            }
        }
        for (site, rate, _) in &sites {
            n.push(format!(
                "Wild, {site}: encounter rate {rate} (`wild_encounters.json`)."
            ));
        }
        // The encounter rules' own notes, and the ones that are off.
        for r in &sec.encounters {
            let sp = if r.species == "*" {
                "any species".to_string()
            } else {
                game_name(&r.species)
            };
            let live = self.d.cond(&self.e, &r.when, Ctx::Battle);
            if is_false(&live) {
                let mut p = vec![];
                params_of(&self.e, &r.when, &mut p);
                n.push(format!(
                    "Wild, {sp}: the rule `if {}: {}` is off (never applies), {}",
                    self.cond(&r.when),
                    match &r.act {
                        EncAct::Run => "run",
                        EncAct::Fight { .. } => "fight",
                        EncAct::Catch(_) => "catch",
                    },
                    p.join(", ")
                ));
            } else if !r.note.is_empty() {
                n.push(format!("Wild, {sp}: {}", r.note));
            }
            match &r.act {
                EncAct::Fight { rules } => {
                    self.rule_notes(n, &format!("Wild fight, {sp}"), rules, Ctx::Battle)
                }
                EncAct::Catch(c) => {
                    self.rule_notes(n, &format!("Catch, {sp}"), &c.rules, Ctx::Battle)
                }
                EncAct::Run => {}
            }
        }
    }

    fn section(&self, out: &mut String, notes: &mut String, i: usize, sec: &Section, badges: u8) {
        let mut n: Vec<String> = vec![];
        let _ = writeln!(out, "\n## {}. {}\n", i + 1, sec.title);
        let _ = writeln!(
            notes,
            "\n## {}. {} (`{}`, to `{}`)\n",
            i + 1,
            sec.title,
            sec.id,
            sec.until
        );
        for s in &sec.notes {
            n.push(s.clone());
        }
        let leads: Vec<String> = sec.notes.iter().filter_map(|s| lead(s)).collect();
        if !leads.is_empty() {
            let _ = writeln!(out, "{}\n", leads.join(" "));
        }
        let hoist = self.section_hoist(sec);
        if let Some(h) = &hoist {
            let _ = writeln!(out, "- In every battle, first: {}.", self.rule(h, None).1);
        }
        self.encounters(out, &mut n, sec, hoist.as_ref());
        for t in &sec.trainers {
            self.trainer(out, &mut n, t, badges, hoist.as_ref());
        }
        for h in &sec.hunts {
            let when = self.d.cond(&self.e, &h.when, Ctx::Field);
            let what = if h.full { "Grind" } else { "Hunt" };
            let mut p = vec![];
            params_of(&self.e, &h.when, &mut p);
            if is_false(&when) || self.e.num(&h.max_s) <= 0.0 {
                n.push(format!(
                    "{what} on {}: off ({}){}",
                    game_name(&h.site),
                    p.join(", "),
                    note(&h.note)
                ));
                continue;
            }
            // `after` is a controller stage, or a trainer of the section (the hunt follows that fight).
            let after = if h.after.starts_with("TRAINER_") {
                format!("right after {}", game_name(&h.after))
            } else {
                format!("after the {}", h.after.replace('-', " "))
            };
            let cond = if is_true(&when) {
                String::new()
            } else {
                format!(", if {}", self.cond(&when))
            };
            let pre = self.d.rules(&self.e, &h.pre, Ctx::Field);
            let pre = if pre.is_empty() {
                String::new()
            } else {
                format!(" First: {}.", self.line(&pre, None, None))
            };
            if h.full {
                let _ = writeln!(
                    out,
                    "- **Grind** {after}{cond}: {} s in the {} grass, wild rules as above.{pre}",
                    self.num(&h.max_s),
                    game_name(&h.site)
                );
            } else {
                let sp: Vec<String> = h.species.iter().map(|s| game_name(s)).collect();
                let _ = writeln!(
                    out,
                    "- **Hunt {}** {after}{cond}, while none owned: walk the {} grass until caught, at most {} s.{pre}",
                    sp.join(" / "),
                    game_name(&h.site),
                    self.num(&h.max_s)
                );
            }
            if !h.note.is_empty() {
                n.push(format!("{what} on {}: {}", game_name(&h.site), h.note));
            }
            self.rule_notes(&mut n, &format!("{what}, before"), &h.pre, Ctx::Field);
        }
        for b in &sec.branches {
            let when = self.d.cond(&self.e, &b.when, Ctx::Field);
            let name = branch_name(&b.name);
            let s = if is_true(&when) {
                "go".to_string()
            } else if is_false(&when) {
                "skip".to_string()
            } else {
                format!("go if {}", self.cond(&when))
            };
            let _ = writeln!(out, "- {name}: {s}.");
            let mut p = vec![];
            params_of(&self.e, &b.when, &mut p);
            n.push(format!(
                "{name} (`{}`): `{}`{}{}",
                b.name,
                self.cond(&b.when),
                if p.is_empty() {
                    String::new()
                } else {
                    format!(", {}", p.join(", "))
                },
                note(&b.note)
            ));
        }
        for sh in &sec.shops {
            let mut what: Vec<String> = vec![];
            if !sh.sell.is_empty() {
                let s: Vec<String> = sh.sell.iter().map(|i| game_name(i)).collect();
                what.push(format!("sell every {}", s.join(", ")));
            }
            if !sh.buy.is_empty() {
                let b: Vec<String> = sh
                    .buy
                    .iter()
                    .map(|(i, k)| format!("{} to {k}", game_name(i)))
                    .collect();
                what.push(format!("buy {}", b.join(", ")));
            }
            if what.is_empty() {
                what.push("nothing".into());
            }
            let _ = writeln!(
                out,
                "- **Mart**, {} ({}): {}.",
                game_name(&sh.mart),
                sh.at.replace('-', " "),
                what.join("; then ")
            );
            if !sh.note.is_empty() {
                n.push(format!("Mart {}: {}", game_name(&sh.mart), sh.note));
            }
        }
        if !sec.logistics.is_empty() {
            let _ = writeln!(out, "- On the way:");
            for l in &sec.logistics {
                let _ = writeln!(out, "  - {l}");
            }
        }
        if sec.controller_fallback {
            let _ = writeln!(
                out,
                "- Trainers and wild Pokémon without a line here: as the controller plays them (not yet \
                 written down)."
            );
            n.push(
                "Base case (`controller_fallback`): a trainer not listed, and a wild species no rule \
                 matches, are played by the old controller's policy, logged as `fallback: controller`."
                    .into(),
            );
        }
        let field = self.d.rules(&self.e, &sec.field, Ctx::Field);
        let mut end: Vec<String> = vec![];
        if !field.is_empty() {
            end.push(self.line(&field, None, None));
        }
        if let Some(t) = &sec.target_hp {
            let v = |n: &Num| {
                let x = self.e.num(n);
                if x <= 1.0 {
                    self.pct(n)
                } else {
                    format!("{x}")
                }
            };
            let band = match (&t.min, &t.max) {
                (Some(a), Some(b)) => format!("HP {}-{}", v(a), v(b)),
                (Some(a), None) => format!("HP >= {}", v(a)),
                (None, Some(b)) => format!("HP <= {}", v(b)),
                (None, None) => "any HP".into(),
            };
            end.push(format!("target {band}"));
            if !t.note.is_empty() {
                n.push(format!("Target HP: {}", t.note));
            }
        }
        if !end.is_empty() {
            let _ = writeln!(out, "- End: {}.", end.join("; "));
        }
        self.rule_notes(&mut n, "End", &sec.field, Ctx::Field);
        for r in &sec.resets {
            let when = self.d.cond(&self.e, &r.when, Ctx::Field);
            let mut p = vec![];
            params_of(&self.e, &r.when, &mut p);
            let p = if p.is_empty() {
                String::new()
            } else {
                format!(" ({})", p.join(", "))
            };
            if is_false(&when) {
                n.push(format!(
                    "Reset `{}` is off{p}: {}",
                    self.cond(&r.when),
                    r.reason
                ));
                continue;
            }
            let _ = writeln!(out, "- **Reset** if {}.", self.cond(&when));
            n.push(format!("Reset if {}: {}{p}", self.cond(&when), r.reason));
        }
        flush_notes(notes, &n);
    }
}

/// A note on one rule, kept structured until the section is written so that the same rule with the
/// same note (one heal rule on every foe of a trainer) is listed once with all its places.
fn rule_note(at: &str, rule: &str, text: &str) -> String {
    format!("\u{1f}{at}\u{1f}{rule}\u{1f}{text}")
}

fn flush_notes(out: &mut String, n: &[String]) {
    let mut done: Vec<usize> = vec![];
    for (i, s) in n.iter().enumerate() {
        if done.contains(&i) {
            continue;
        }
        let Some(rest) = s.strip_prefix('\u{1f}') else {
            let _ = writeln!(out, "- {s}");
            continue;
        };
        let parts: Vec<&str> = rest.splitn(3, '\u{1f}').collect();
        let (rule, text) = (parts[1], parts[2]);
        let mut at: Vec<&str> = vec![parts[0]];
        for (j, t) in n.iter().enumerate().skip(i + 1) {
            let Some(r) = t.strip_prefix('\u{1f}') else {
                continue;
            };
            let q: Vec<&str> = r.splitn(3, '\u{1f}').collect();
            if q[1] == rule && q[2] == text {
                at.push(q[0]);
                done.push(j);
            }
        }
        // "Colton, Caterpie; Colton, Weedle" -> "Colton (Caterpie, Weedle)".
        let mut grouped: Vec<(&str, Vec<&str>)> = vec![];
        for a in &at {
            let (head, tail) = a.split_once(", ").unwrap_or((a, ""));
            match grouped.iter_mut().find(|g| g.0 == head) {
                Some(g) if !tail.is_empty() => g.1.push(tail),
                Some(_) => {}
                None => {
                    grouped.push((head, [tail].into_iter().filter(|t| !t.is_empty()).collect()))
                }
            }
        }
        let at: Vec<String> = grouped
            .iter()
            .map(|(h, t)| match t.len() {
                0 => h.to_string(),
                1 => format!("{h}, {}", t[0]),
                _ => format!("{h} ({})", t.join(", ")),
            })
            .collect();
        let _ = writeln!(out, "- {}: `{rule}`: {text}", at.join("; "));
    }
}

fn note(n: &str) -> String {
    if n.is_empty() {
        String::new()
    } else {
        format!(" ({n})")
    }
}

fn stat_label(s: &str) -> &'static str {
    match s {
        "hp" => "HP",
        "atk" => "Atk",
        "def" => "Def",
        "spe" => "Spe",
        "spa" => "SpA",
        "spd" => "SpD",
        "acc" => "Acc",
        "eva" => "Eva",
        _ => "?",
    }
}

/// The rule holds only in Torrent (so its damage fact assumes it).
fn mentions_torrent(c: &Cond) -> bool {
    match c {
        Cond::Torrent => true,
        Cond::All(v) => v.iter().any(mentions_torrent),
        _ => false,
    }
}

/// Badge bits after the leaders of sections before `i` (bit 0 Boulder: Atk x1.1, `pokemon.c`
/// `CalculateBaseDamage`; the other early badges boost nothing used here).
fn badges_before(pb: &Playbook, i: usize) -> u8 {
    let mut b = 0u8;
    for sec in &pb.sections[..i] {
        for t in &sec.trainers {
            match t.trainer.as_str() {
                "TRAINER_LEADER_BROCK" => b |= 1,
                "TRAINER_LEADER_MISTY" => b |= 2,
                _ => {}
            }
        }
    }
    b
}

/// Both documents: (`playbook.md`, `playbook-notes.md`).
pub fn render_both(pb: &Playbook, dex: &Dex) -> (String, String) {
    let mut r = R {
        e: Engine::new(pb, dex),
        dex,
        d: Domain::of(pb, dex),
        starter: dex.id(&pb.starter),
        lg: pb.version == "LG",
    };
    let version = if r.lg { "LeafGreen" } else { "FireRed" };
    let mut out = String::new();
    let mut notes = String::new();
    let _ = writeln!(
        out,
        "# Playbook {}: {}, {version}\n",
        pb.name,
        game_name(&pb.starter)
    );
    let _ = writeln!(
        out,
        "What to do, stretch by stretch. Why each rule is there (sources, simulator numbers, the \
         parameters) is in `playbook-notes.md`. Generated from `playbook.json` by \
         `frlg-human playbook-render`: do not edit by hand.\n"
    );
    let _ = writeln!(
        out,
        "Reading it: rules apply left to right, the first that fits wins; HP is your lead's; a Potion \
         rule needs one in the bag. Damage facts hold for every accepted starter at the stated level \
         (min roll, no crit); \"[faster; Tackle <= 7, crit 14]\" is who moves first and the foe's \
         hardest hit.\n"
    );
    let _ = writeln!(
        notes,
        "# Playbook {} notes: {}, {version}\n",
        pb.name,
        game_name(&pb.starter)
    );
    let _ = writeln!(
        notes,
        "The why behind `playbook.md`: the notes, citations and simulator numbers of `playbook.json`, \
         keyed by section and rule (rules as `playbook.md` words them), the rules the current \
         parameters switch off, and the parameters. Generated by `frlg-human playbook-render`: do \
         not edit by hand.\n"
    );
    let leads: Vec<String> = pb.notes.iter().filter_map(|n| lead(n)).collect();
    for l in &leads {
        let _ = writeln!(out, "- {l}");
    }
    if !leads.is_empty() {
        out.push('\n');
    }
    for n in &pb.notes {
        let _ = writeln!(notes, "- {n}");
    }
    let s = &pb.setup;
    let o = &s.options;
    let _ = writeln!(out, "## Setup\n");
    let _ = writeln!(
        out,
        "- Save with the options: text {}, battle scene {}, battle style {}, button mode {}, sound {}.",
        o.text, o.scene, o.style, o.button_mode, o.sound
    );
    let _ = writeln!(
        out,
        "- Title screen: press A {:.2} s after the title fades in (wild seed {}).",
        s.title_press_s, s.wild_seed
    );
    let iv: Vec<String> = ["HP", "Atk", "Def", "Spe", "SpA", "SpD"]
        .iter()
        .zip(s.starter.min_iv)
        .filter(|(_, v)| *v > 0)
        .map(|(n, v)| format!("{n} >= {v}"))
        .collect();
    let target = format!(
        "{}, {}, IVs {}",
        game_name(&pb.starter),
        s.starter.natures.join(" or "),
        iv.join(", ")
    );
    if s.starter.frame_hi > 0 {
        let _ = writeln!(
            out,
            "- Bedroom: read the ID No. on the trainer card and look up its earliest FRAME >= {} for \
             {target}. None by FRAME {}: reset (dead ID).",
            s.starter.frame_lo, s.starter.frame_hi
        );
        let _ = writeln!(
            out,
            "- At the ball: wait for that FRAME (about 64 a second), then check the summary; not the \
             target: reset."
        );
    } else {
        let _ = writeln!(out, "- Starter: {target}.");
    }
    for n in &s.notes {
        if let Some(l) = lead(n) {
            let _ = writeln!(out, "- {l}");
        }
    }
    let _ = writeln!(notes, "\n## Setup\n");
    let _ = writeln!(notes, "- Starter target: {}.", s.starter.source);
    for n in &s.notes {
        let _ = writeln!(notes, "- {n}");
    }
    for (i, sec) in pb.sections.iter().enumerate() {
        r.d = Domain::upto(pb, dex, i);
        r.section(&mut out, &mut notes, i, sec, badges_before(pb, i));
    }
    if !pb.params.is_empty() {
        let _ = writeln!(notes, "\n## Parameters\n");
        let _ = writeln!(notes, "| parameter | value |\n| --- | --- |");
        for (k, v) in &pb.params {
            let _ = writeln!(notes, "| `{k}` | {v} |");
        }
    }
    (out, notes)
}

/// `playbook.md`.
pub fn render(pb: &Playbook, dex: &Dex) -> String {
    render_both(pb, dex).0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn names() {
        assert_eq!(pretty("SPECIES_NIDORAN_F"), "Nidoran F");
        assert_eq!(game_name("SPECIES_NIDORAN_F"), "Nidoran♀");
        assert_eq!(game_name("MOVE_WATER_GUN"), "Water Gun");
        assert_eq!(game_name("ITEM_POKE_BALL"), "Poké Ball");
        assert_eq!(game_name("TRAINER_LEADER_BROCK"), "Leader Brock");
        assert_eq!(game_name("TRAINER_SWIMMER_MALE_LUIS"), "Swimmer Luis");
        assert_eq!(game_name("MAP_MT_MOON_B2F"), "Mt. Moon B2F");
        assert_eq!(game_name("MAP_ROUTE3"), "Route 3");
        assert_eq!(branch_name("mt-moon-center"), "Mt. Moon Center");
        let pb: Playbook = serde_json::from_str(
            r#"{"name": "t", "version": "LG", "starter": "SPECIES_SQUIRTLE",
              "setup": {"options": {"text": "f", "scene": "o", "style": "s", "button_mode": "l", "sound": "s"},
                        "title_press_s": 1, "wild_seed": 1,
                        "starter": {"natures": ["Rash"], "min_iv": [0,0,0,0,0,0], "source": "t"}},
              "sections": []}"#,
        )
        .unwrap();
        let dex = Dex::load();
        let e = Engine::new(&pb, &dex);
        assert_eq!(
            act_label(&e, &Act::Move("MOVE_WATER_GUN".into())),
            "Water Gun"
        );
        assert_eq!(
            act_label(&e, &Act::Ball("ITEM_POKE_BALL".into())),
            "throw a Poké Ball"
        );
        assert_eq!(
            lead("Repel on (the controller's `repel_on`). More text here."),
            Some("Repel on.".into())
        );
    }

    /// The battle-text conditions read as the human would say them.
    #[test]
    fn battle_text_conditions_in_human_terms() {
        let dex = Dex::load();
        let json = std::fs::read_to_string(root().join(super::super::PLAYBOOK_JSON)).unwrap();
        let pb = super::super::parse(&json).unwrap();
        let r = R {
            e: Engine::new(&pb, &dex),
            dex: &dex,
            d: Domain::of(&pb, &dex),
            starter: dex.id(&pb.starter),
            lg: true,
        };
        let c: Cond = serde_json::from_str(
            r#"{"all": ["moved_first", "crit_taken", {"not": "missed"}, "super_effective"]}"#,
        )
        .unwrap();
        assert_eq!(
            r.cond(&c),
            "we moved first last turn and after its crit and not (after our move missed) \
             and after \"super effective\" on our move"
        );
        assert_eq!(
            r.cond(&Cond::Not(Box::new(Cond::MovedFirst))),
            "it moved first last turn"
        );
        assert_eq!(r.cond(&Cond::CritDealt), "after our crit");
        assert_eq!(r.cond(&Cond::FoeMissed), "after its move missed");
        assert_eq!(
            r.cond(&Cond::FoeNotVeryEffective),
            "after \"not very effective\" on its move"
        );
    }

    /// The committed `playbook.md` and `playbook-notes.md` are the rendering of the committed
    /// `playbook.json`.
    #[test]
    fn md_is_current() {
        let dex = Dex::load();
        let json = std::fs::read_to_string(root().join(super::super::PLAYBOOK_JSON)).unwrap();
        let pb = super::super::parse(&json).unwrap();
        let (md, notes) = render_both(&pb, &dex);
        let stale = "is stale: run `frlg-human playbook-render`";
        let have = std::fs::read_to_string(root().join(super::super::PLAYBOOK_MD)).unwrap();
        assert!(have == md, "human-run/playbook/playbook.md {stale}");
        let have = std::fs::read_to_string(root().join(NOTES_MD)).unwrap_or_default();
        assert!(have == notes, "{NOTES_MD} {stale}");
    }

    /// No rule the parameters switch off reaches `playbook.md`.
    #[test]
    fn no_disabled_thresholds_in_the_md() {
        let dex = Dex::load();
        let json = std::fs::read_to_string(root().join(super::super::PLAYBOOK_JSON)).unwrap();
        let pb = super::super::parse(&json).unwrap();
        let md = render(&pb, &dex);
        for bad in [
            "Lv <= 0",
            "HP <= 0",
            "HP >= 110 %",
            "MOVE_",
            "ITEM_",
            "SPECIES_",
            "never",
        ] {
            assert!(!md.contains(bad), "playbook.md contains {bad:?}");
        }
    }
}
