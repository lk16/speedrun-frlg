//! `playbook.md` from `playbook.json`: concise bullets, one section per stretch. Generated, never
//! edited by hand (`tests::md_is_current` fails when the committed file is stale; regenerate with
//! `frlg-human playbook-render`).
use std::fmt::Write as _;

use crate::data::{Area, Dex};

use super::engine::Engine;
use super::facts;
use super::schema::{Act, Cond, EncAct, Num, Playbook, Rule, Section, TrainerPlan};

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

fn mmss(s: f64) -> String {
    let s = s.round() as i64;
    format!("{}:{:02}", s / 60, s % 60)
}

struct R<'a> {
    e: Engine<'a>,
    dex: &'a Dex,
    starter: usize,
    lg: bool,
}

impl R<'_> {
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

    /// Always true with the current parameters (`HP >= 0 %`, `timer >= 0:00`): left out of the text.
    fn trivial(&self, c: &Cond) -> bool {
        match c {
            Cond::Always => true,
            Cond::All(v) => v.iter().all(|c| self.trivial(c)),
            Cond::HpFracGe(n) | Cond::HpGe(n) | Cond::TimerGe(n) => self.e.num(n) <= 0.0,
            _ => false,
        }
    }

    /// Never true with the current parameters (`its first 0 turns`): the rule is left out.
    fn never(&self, c: &Cond) -> bool {
        match c {
            Cond::FoeTurnLt(n) => self.e.num(n) <= 0.0,
            Cond::All(v) => v.iter().any(|c| self.never(c)),
            _ => false,
        }
    }

    fn cond(&self, c: &Cond) -> String {
        match c {
            Cond::Always => "always".into(),
            Cond::All(v) => v
                .iter()
                .filter(|c| !self.trivial(c))
                .map(|c| self.cond(c))
                .collect::<Vec<_>>()
                .join(" and "),
            Cond::Any(v) => format!(
                "({})",
                v.iter()
                    .map(|c| self.cond(c))
                    .collect::<Vec<_>>()
                    .join(" or ")
            ),
            Cond::Not(c) => match c.as_ref() {
                Cond::Torrent => "not in Torrent".into(),
                Cond::Status(s) => format!("not {s}"),
                Cond::Owned(s) => format!("no {} yet", pretty(s)),
                Cond::FoeTurnGe(1) => "its first turn".into(),
                Cond::MovedFirst => "it moved first last turn".into(),
                c => format!("not ({})", self.cond(c)),
            },
            Cond::HpLe(n) => format!("HP <= {}", self.num(n)),
            Cond::HpGe(n) => format!("HP >= {}", self.num(n)),
            Cond::HpFracLe(n) => format!("HP <= {}", self.pct(n)),
            Cond::HpFracGe(n) => format!("HP >= {}", self.pct(n)),
            Cond::Torrent => "in Torrent (HP <= 1/3)".into(),
            Cond::Status(s) => s.clone(),
            Cond::FoeBarLe(n) => format!("foe bar <= {}", self.pct(n)),
            Cond::FoeBarGt(n) => format!("foe bar > {}", self.pct(n)),
            Cond::FoeColor(c) => format!("foe bar {c}"),
            Cond::FoeStatus(s) => format!("foe {s}"),
            Cond::FoeLevelGe(l) => format!("foe Lv >= {l}"),
            Cond::FoeTurnGe(t) => format!("foe out {t}+ turns"),
            Cond::FoeTurnLt(n) => match self.e.num(n) as u32 {
                1 => "its first turn".into(),
                k => format!("its first {k} turns"),
            },
            Cond::FoeUsed(m) => format!("it used {}", pretty(m)),
            Cond::MovedFirst => "we moved first last turn".into(),
            Cond::CritTaken => "after its crit".into(),
            Cond::CritDealt => "after our crit".into(),
            Cond::Missed => "after our move missed".into(),
            Cond::FoeMissed => "after its move missed".into(),
            Cond::SuperEffective => "after \"super effective\" on our move".into(),
            Cond::NotVeryEffective => "after \"not very effective\" on our move".into(),
            Cond::FoeSuperEffective => "after \"super effective\" on its move".into(),
            Cond::FoeNotVeryEffective => "after \"not very effective\" on its move".into(),
            Cond::HaveGe { item, n } => format!("{n}+ {}", pretty(item)),
            Cond::Owned(s) => format!("{} owned", pretty(s)),
            Cond::TimerGe(n) => format!("timer >= {}", mmss(self.e.num(n))),
            Cond::TimerLe(n) => format!("timer <= {}", mmss(self.e.num(n))),
            Cond::LevelGe(n) => format!("Lv >= {}", self.num(n)),
            Cond::LevelLe(n) => format!("Lv <= {}", self.num(n)),
            Cond::StatGe { stat, v } => format!("{} >= {}", stat_label(stat), self.num(v)),
            Cond::IvGe { stat, v } => format!("{} IV >= {}", stat_label(stat), self.num(v)),
            Cond::Nature(v) => v.join("/"),
            Cond::PpLe { mv, n } => format!("{} PP <= {n}", pretty(mv)),
            Cond::Trainer(t) => pretty(t),
            Cond::Lost(t) => format!("lost to {}", pretty(t)),
        }
    }

    /// An action with its damage fact against `foe` at the plan's level.
    fn act(&self, a: &Act, f: Option<&FactCtx>, torrent_rule: bool) -> String {
        match a {
            Act::Move(m) => {
                let mut s = pretty(m);
                if let (Some(f), Some(&mv)) = (f, self.dex.move_index(m)) {
                    let ko = if f.torrent || torrent_rule {
                        facts::ko_fact(
                            self.dex,
                            &self.e.pb.setup.starter,
                            self.starter,
                            f.level,
                            f.badges,
                            mv,
                            &f.foe,
                            true,
                        )
                    } else {
                        // Out of Torrent, with the Torrent count when it differs ("2 hits; OHKO in
                        // Torrent"): the human sees his HP and knows which one applies.
                        facts::ko_fact_both(
                            self.dex,
                            &self.e.pb.setup.starter,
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
            Act::Item(i) => pretty(i),
            Act::Ball(b) => format!("throw a {}", pretty(b)),
            Act::Switch(n) => format!("switch to slot {n}"),
            Act::Run => "run".into(),
            Act::Repeat => "repeat the last move".into(),
            Act::Reset(r) => format!("reset ({r})"),
            Act::PoisonWalk(n) => format!("walk poisoned down to {} HP", self.num(n)),
        }
    }

    /// A rule list on one line: "if A: x; if B: y; else z" (or just "z").
    fn rules_line(&self, rules: &[Rule], f: Option<&FactCtx>) -> String {
        let mut parts = vec![];
        for r in rules.iter().filter(|r| !self.never(&r.when)) {
            let a = self.act(&r.then, f, mentions_torrent(&r.when));
            let note = note(&r.note);
            if self.trivial(&r.when) {
                if parts.is_empty() {
                    parts.push(format!("{a}{note}"));
                } else {
                    parts.push(format!("else {a}{note}"));
                }
                break;
            }
            parts.push(format!("if {}: {a}{note}", self.cond(&r.when)));
        }
        if parts.is_empty() {
            "repeat the last move".into()
        } else {
            parts.join("; ")
        }
    }

    fn rules_tree(&self, out: &mut String, indent: &str, rules: &[Rule], f: Option<&FactCtx>) {
        for (i, r) in rules.iter().filter(|r| !self.never(&r.when)).enumerate() {
            let a = self.act(&r.then, f, mentions_torrent(&r.when));
            let head = if self.trivial(&r.when) {
                if i == 0 {
                    String::new()
                } else {
                    "else: ".into()
                }
            } else {
                format!("if {}: ", self.cond(&r.when))
            };
            let _ = writeln!(out, "{indent}- {head}{a}{}", note(&r.note));
            if self.trivial(&r.when) {
                break;
            }
        }
    }

    fn trainer(&self, out: &mut String, t: &TrainerPlan, badges: u8) {
        let fight = self.dex.fight(&t.trainer);
        let party: Vec<String> = fight
            .full
            .iter()
            .map(|m| {
                format!(
                    "{} Lv {}",
                    pretty(&self.dex.species[m.species].name),
                    m.level
                )
            })
            .collect();
        let mut head = format!("**{}** ({})", pretty(&t.trainer), party.join(", "));
        if t.optional {
            match &t.fight_if {
                Some(c) => head.push_str(&format!(", optional: fight if {}", self.cond(c))),
                None => head.push_str(", optional: fight"),
            }
        }
        if let Some(l) = t.level {
            head.push_str(&format!(
                "; facts at Lv {l}{}",
                if t.torrent { " in Torrent" } else { "" }
            ));
        }
        head.push_str(&note(&t.note));
        let _ = writeln!(out, "- {head}");
        if !t.pre.is_empty() {
            let _ = writeln!(out, "  - before: {}", self.rules_line(&t.pre, None));
        }
        // One line per foe mon, in party order.
        for m in &fight.full {
            let sp = &self.dex.species[m.species].name;
            let rules = t
                .mons
                .iter()
                .find(|p| p.species == *sp || p.species == "*")
                .map(|p| p.rules.as_slice())
                .unwrap_or(t.default.as_slice());
            let fc = t.level.map(|level| FactCtx {
                level,
                badges,
                foe: m.clone(),
                torrent: t.torrent,
            });
            let label = format!("{} Lv {}", pretty(sp), m.level);
            let speed = fc
                .as_ref()
                .map(|f| {
                    let speed = facts::speed_fact(
                        self.dex,
                        &self.e.pb.setup.starter,
                        self.starter,
                        f.level,
                        badges,
                        &f.foe,
                    );
                    // Its hardest hit on the weakest accepted starter: the floor of the HP window
                    // (more HP than the first number survives any non-crit hit).
                    let hit = facts::worst_hit(
                        self.dex,
                        &self.e.pb.setup.starter,
                        self.starter,
                        f.level,
                        badges,
                        &f.foe,
                    )
                    .map(|(mv, hi, crit)| format!("{} hits up to {hi}, crit {crit}", pretty(&mv)))
                    .unwrap_or_default();
                    [speed, hit]
                        .into_iter()
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .join("; ")
                })
                .filter(|s| !s.is_empty())
                .map(|s| format!(" [{s}]"))
                .unwrap_or_default();
            if t.tree {
                let _ = writeln!(out, "  - {label}{speed}:");
                self.rules_tree(out, "    ", rules, fc.as_ref());
            } else {
                let _ = writeln!(
                    out,
                    "  - {label}{speed}: {}",
                    self.rules_line(rules, fc.as_ref())
                );
            }
        }
    }

    fn encounters(&self, out: &mut String, sec: &Section) {
        for site in &sec.sites {
            let Some((rate, slots, weights)) = self.dex.area(site, Area::Land, self.lg, "none")
            else {
                let _ = writeln!(out, "- {}: no land encounters", pretty(site));
                continue;
            };
            // Per species: total slot weight and level range (`wild_encounters.json`
            // `encounter_rates` 20/20/10/10/10/10/5/5/4/4/1/1).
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
            let _ = writeln!(out, "- {} (rate {rate}):", pretty(site));
            for (sp, w, lo, hi) in agg {
                let name = &self.dex.species[sp].name;
                let lv = if lo == hi {
                    format!("Lv {lo}")
                } else {
                    format!("Lv {lo}-{hi}")
                };
                let _ = writeln!(
                    out,
                    "  - {} {w} %, {lv}: {}",
                    pretty(name),
                    self.enc_line(sec, name)
                );
            }
        }
    }

    fn enc_line(&self, sec: &Section, species: &str) -> String {
        let mut parts = vec![];
        for r in sec
            .encounters
            .iter()
            .filter(|r| r.species == "*" || r.species == species)
        {
            let a = match &r.act {
                EncAct::Run => "run".to_string(),
                EncAct::Fight { rules } if rules.is_empty() => "fight".to_string(),
                EncAct::Fight { rules } => format!("fight: {}", self.rules_line(rules, None)),
                EncAct::Catch(c) => {
                    let mut s = "catch".to_string();
                    if !c.rules.is_empty() {
                        s.push_str(&format!(" ({})", self.rules_line(&c.rules, None)));
                    }
                    if let Some(w) = &c.weaken {
                        s.push_str(&format!(
                            ": {} while the bar is above {}, then",
                            pretty(w),
                            self.pct(&c.throw_below)
                        ));
                    } else {
                        s.push(':');
                    }
                    s.push_str(&format!(
                        " {} (up to {})",
                        pretty(&c.ball),
                        self.num(&c.max_balls)
                    ));
                    s
                }
            };
            let n = note(&r.note);
            // A catch applies only while the species is not owned, so the rules after it still count.
            if self.trivial(&r.when) && matches!(r.act, EncAct::Catch(_)) {
                parts.push(format!("if none owned: {a}{n}"));
                continue;
            }
            if self.trivial(&r.when) {
                if parts.is_empty() {
                    parts.push(format!("{a}{n}"));
                } else {
                    parts.push(format!("else {a}{n}"));
                }
                break;
            }
            parts.push(format!("if {}: {a}{n}", self.cond(&r.when)));
        }
        if parts.is_empty() {
            "run".into()
        } else {
            parts.join("; ")
        }
    }

    fn section(&self, out: &mut String, i: usize, sec: &Section, badges: u8) {
        let _ = writeln!(out, "\n## {}. {} (to `{}`)\n", i + 1, sec.title, sec.until);
        for n in &sec.notes {
            let _ = writeln!(out, "{n}\n");
        }
        if !sec.sites.is_empty() {
            let _ = writeln!(out, "Encounters, by rate:\n");
            self.encounters(out, sec);
            out.push('\n');
        }
        for h in &sec.hunts {
            let sp: Vec<String> = h.species.iter().map(|s| pretty(s)).collect();
            // `after` is a controller stage, or a trainer of the section (the hunt follows that fight).
            let after = if h.after.starts_with("TRAINER_") {
                format!("right after {}", pretty(&h.after))
            } else {
                format!("after `{}`", h.after)
            };
            let when = if self.trivial(&h.when) {
                String::new()
            } else {
                format!(" if {}", self.cond(&h.when))
            };
            if h.full {
                let _ = writeln!(
                    out,
                    "Grind{when} ({after}): walk the {} grass for {} s, encounters as above{}.\n",
                    pretty(&h.site),
                    self.num(&h.max_s),
                    note(&h.note)
                );
            } else {
                let pre = if h.pre.is_empty() {
                    String::new()
                } else {
                    format!(" First: {}.", self.rules_line(&h.pre, None))
                };
                let _ = writeln!(
                    out,
                    "Hunt{when} ({after}): walk the {} grass for {} until caught, at most {} s{}.{pre}\n",
                    pretty(&h.site),
                    sp.join(" / "),
                    self.num(&h.max_s),
                    note(&h.note)
                );
            }
        }
        if !sec.trainers.is_empty() {
            let _ = writeln!(out, "Trainers, in order:\n");
            for t in &sec.trainers {
                self.trainer(out, t, badges);
            }
            out.push('\n');
        }
        for b in &sec.branches {
            let when = if self.trivial(&b.when) {
                "always".to_string()
            } else {
                self.cond(&b.when)
            };
            let _ = writeln!(
                out,
                "Route choice `{}`: take it if {when}{}.\n",
                b.name,
                note(&b.note)
            );
        }
        if !sec.field.is_empty() {
            let _ = writeln!(out, "At the end: {}.\n", self.rules_line(&sec.field, None));
        }
        if let Some(t) = &sec.target_hp {
            let band = match (&t.min, &t.max) {
                (Some(a), Some(b)) => format!("{}-{}", self.num(a), self.num(b)),
                (Some(a), None) => format!(">= {}", self.num(a)),
                (None, Some(b)) => format!("<= {}", self.num(b)),
                (None, None) => "any".into(),
            };
            let _ = writeln!(out, "Target HP at the end: {band}{}.\n", note(&t.note));
        }
        for r in &sec.resets {
            let _ = writeln!(out, "Reset if {}: {}.\n", self.cond(&r.when), r.reason);
        }
    }
}

struct FactCtx {
    level: u32,
    badges: u8,
    foe: crate::data::PartyMon,
    torrent: bool,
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

/// The whole document.
pub fn render(pb: &Playbook, dex: &Dex) -> String {
    let r = R {
        e: Engine::new(pb, dex),
        dex,
        starter: dex.id(&pb.starter),
        lg: pb.version == "LG",
    };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Playbook {}: {} ({})\n",
        pb.name,
        pretty(&pb.starter),
        if r.lg { "LeafGreen" } else { "FireRed" }
    );
    let _ = writeln!(
        out,
        "Generated from `playbook.json` by `frlg-human playbook-render`; do not edit by hand. Damage facts: \
         min roll, no crit, every accepted starter at the stated level with no EVs; a condition every \
         accepted starter meets is left out. Stats are as the summary screen shows them.\n"
    );
    for n in &pb.notes {
        let _ = writeln!(out, "{n}\n");
    }
    let s = &pb.setup;
    let o = &s.options;
    let _ = writeln!(out, "## 0. Setup\n");
    let _ = writeln!(
        out,
        "- Cartridge save with the options: text {}, battle scene {}, battle style {}, button mode {}, sound {}.",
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
    let _ = writeln!(
        out,
        "- Starter: {}, {} nature, IVs {} ({}).",
        pretty(&pb.starter),
        s.starter.natures.join(" or "),
        iv.join(", "),
        s.starter.source
    );
    if s.starter.frame_hi > 0 {
        let _ = writeln!(
            out,
            "- Trainer card in the bedroom: read the ID No., look up its earliest target FRAME >= {} \
             (the rule above). No target by FRAME {}: reset at once (dead ID). Then wait at the ball \
             for the target (about 64 FRAMEs a second) and check the stats screen: not the target, reset.",
            s.starter.frame_lo, s.starter.frame_hi
        );
    }
    for n in &s.notes {
        let _ = writeln!(out, "- {n}");
    }
    for (i, sec) in pb.sections.iter().enumerate() {
        r.section(&mut out, i, sec, badges_before(pb, i));
    }
    if !pb.params.is_empty() {
        let _ = writeln!(out, "\n## Parameters\n");
        for (k, v) in &pb.params {
            let _ = writeln!(out, "- `{k}` = {v}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn pretty_names() {
        assert_eq!(pretty("SPECIES_NIDORAN_F"), "Nidoran F");
        assert_eq!(pretty("MOVE_WATER_GUN"), "Water Gun");
        assert_eq!(pretty("TRAINER_LEADER_BROCK"), "Leader Brock");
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

    /// The committed `playbook.md` is the rendering of the committed `playbook.json`.
    #[test]
    fn md_is_current() {
        let dex = Dex::load();
        let json = std::fs::read_to_string(root().join(super::super::PLAYBOOK_JSON)).unwrap();
        let pb = super::super::parse(&json).unwrap();
        let md = std::fs::read_to_string(root().join(super::super::PLAYBOOK_MD)).unwrap();
        assert!(
            md == render(&pb, &dex),
            "human-run/playbook/playbook.md is stale: run `frlg-human playbook-render`"
        );
    }
}
