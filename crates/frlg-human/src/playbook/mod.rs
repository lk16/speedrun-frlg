//! The observable-rule playbook (`human-run/playbook/DESIGN.md`).
//!
//! - [`schema`]: the serde types of `human-run/playbook/playbook.json` (data, mutable by the optimiser).
//! - [`obs`]: the observation struct, the honesty boundary. Both executors build it.
//! - [`engine`]: the one rule evaluator both executors call.
//! - [`facts`], [`render`]: the generated `playbook.md` and its damage facts.
pub mod compose;
pub mod engine;
pub mod facts;
pub mod fidelity;
pub mod obs;
pub mod render;
pub mod schema;
pub mod sim_sections;
pub mod simplify;
pub mod simx;

pub use engine::{BattleMem, EncDecision, Engine};
pub use obs::Obs;
pub use schema::Playbook;

use crate::data::Dex;
use schema::{Act, Cond, EncAct, Num, Rule};

/// The committed playbook, relative to the repository root.
pub const PLAYBOOK_JSON: &str = "human-run/playbook/playbook.json";
/// Its generated rendering.
pub const PLAYBOOK_MD: &str = "human-run/playbook/playbook.md";

/// Parse a playbook.
pub fn parse(text: &str) -> Result<Playbook, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}

fn conds<'c>(c: &'c Cond, out: &mut Vec<&'c Cond>) {
    out.push(c);
    match c {
        Cond::All(v) | Cond::Any(v) => v.iter().for_each(|c| conds(c, out)),
        Cond::Not(c) => conds(c, out),
        _ => {}
    }
}

struct Check<'a> {
    pb: &'a Playbook,
    dex: &'a Dex,
    bad: Vec<String>,
}

impl Check<'_> {
    fn sp(&mut self, s: &str) {
        if s != "*" && !self.dex.has_species(s) {
            self.bad.push(format!("species {s}"));
        }
    }
    fn mv(&mut self, m: &str) {
        if !self.dex.has_move(m) {
            self.bad.push(format!("move {m}"));
        }
    }
    fn it(&mut self, i: &str) {
        if !self.dex.item_prices.contains_key(i) {
            self.bad.push(format!("item {i}"));
        }
    }
    fn num(&mut self, n: &Num) {
        if let Num::Param { param } = n {
            if !self.pb.params.contains_key(param) {
                self.bad.push(format!("param {param}"));
            }
        }
    }
    fn cond(&mut self, c: &Cond) {
        let mut all = vec![];
        conds(c, &mut all);
        for c in all {
            match c {
                Cond::HpLe(n)
                | Cond::HpGe(n)
                | Cond::HpFracLe(n)
                | Cond::HpFracGe(n)
                | Cond::FoeBarLe(n)
                | Cond::FoeBarGt(n)
                | Cond::TimerGe(n)
                | Cond::TimerLe(n)
                | Cond::LevelGe(n)
                | Cond::LevelLe(n)
                | Cond::FoeTurnLt(n) => self.num(n),
                Cond::StatGe { v, .. } | Cond::IvGe { v, .. } => self.num(v),
                Cond::FoeUsed(m) | Cond::PpLe { mv: m, .. } => self.mv(m),
                Cond::HaveGe { item, .. } => self.it(item),
                Cond::Owned(s) | Cond::PartyAlive(s) => self.sp(s),
                Cond::Trainer(t) | Cond::Lost(t) if !self.dex.has_trainer(t) => {
                    self.bad.push(format!("trainer {t}"));
                }
                _ => {}
            }
        }
    }
    fn rules(&mut self, rules: &[Rule]) {
        for r in rules {
            self.cond(&r.when);
            match &r.then {
                Act::Move(m) => self.mv(m),
                Act::Item(i) | Act::Ball(i) => self.it(i),
                Act::PoisonWalk(n) => self.num(n),
                Act::SwitchTo(s) => self.sp(s),
                _ => {}
            }
        }
    }
}

/// Every name in the playbook that the dex does not know, and every unknown parameter.
pub fn validate(pb: &Playbook, dex: &Dex) -> Vec<String> {
    let mut c = Check {
        pb,
        dex,
        bad: vec![],
    };
    c.sp(&pb.starter);
    for sec in &pb.sections {
        for s in &sec.sites {
            if !dex.has_site(s) {
                c.bad.push(format!("site {s}"));
            }
        }
        for e in &sec.encounters {
            c.sp(&e.species);
            c.cond(&e.when);
            match &e.act {
                EncAct::Fight { rules } => c.rules(rules),
                EncAct::Catch(p) => {
                    c.rules(&p.rules);
                    c.it(&p.ball);
                    c.num(&p.max_balls);
                    c.num(&p.throw_below);
                    if let Some(w) = &p.weaken {
                        c.mv(w);
                    }
                }
                EncAct::Run => {}
            }
        }
        for t in &sec.trainers {
            if !dex.has_trainer(&t.trainer) {
                c.bad.push(format!("trainer {}", t.trainer));
            }
            if let Some(f) = &t.fight_if {
                c.cond(f);
            }
            c.rules(&t.pre);
            c.rules(&t.default);
            for m in &t.mons {
                c.sp(&m.species);
                c.rules(&m.rules);
            }
        }
        for h in &sec.hunts {
            c.cond(&h.when);
            c.rules(&h.pre);
            c.num(&h.max_s);
            h.species.iter().for_each(|s| c.sp(s));
            if !dex.has_site(&h.site) {
                c.bad.push(format!("site {}", h.site));
            }
        }
        c.rules(&sec.field);
        for b in &sec.branches {
            c.cond(&b.when);
        }
        for r in &sec.resets {
            c.cond(&r.when);
        }
        if let Some(t) = &sec.target_hp {
            for n in t.min.iter().chain(t.max.iter()) {
                c.num(n);
            }
        }
        for sh in &sec.shops {
            sh.buy.iter().for_each(|(i, _)| c.it(i));
            sh.sell.iter().for_each(|i| c.it(i));
            if !sh.mart.starts_with("MAP_") {
                c.bad.push(format!("mart {}", sh.mart));
            }
        }
    }
    c.bad
}

/// `frlg-human playbook-render [playbook.json] [out.md] [notes.md]`.
pub fn cli_render(args: &[String], dex: &Dex) {
    let src = args.get(1).map_or(PLAYBOOK_JSON, String::as_str);
    let dst = args.get(2).map_or(PLAYBOOK_MD, String::as_str);
    let text = std::fs::read_to_string(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let pb = parse(&text).unwrap_or_else(|e| panic!("{src}: {e}"));
    let bad = validate(&pb, dex);
    if !bad.is_empty() {
        eprintln!("{src}: unknown names: {}", bad.join(", "));
        std::process::exit(1);
    }
    let notes = args.get(3).map_or(render::NOTES_MD, String::as_str);
    let (md, nt) = render::render_both(&pb, dex);
    std::fs::write(dst, md).unwrap_or_else(|e| panic!("{dst}: {e}"));
    std::fs::write(notes, nt).unwrap_or_else(|e| panic!("{notes}: {e}"));
    eprintln!("wrote {dst} and {notes}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_playbook_is_valid() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join(PLAYBOOK_JSON)).unwrap();
        let pb = parse(&text).unwrap();
        let dex = Dex::load();
        assert_eq!(validate(&pb, &dex), Vec::<String>::new());
    }

    /// The base-case section fields (`playbook/EXTEND.md`): marts, logistics and the controller
    /// fallback parse, validate and render in human terms.
    #[test]
    fn shops_and_logistics_render() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut pb = parse(&std::fs::read_to_string(root.join(PLAYBOOK_JSON)).unwrap()).unwrap();
        let sec: schema::Section = serde_json::from_str(
            r#"{"id": "t", "title": "Test", "until": "xbuy", "controller_fallback": true,
                "shops": [{"at": "xbuy", "mart": "MAP_CELADON_CITY_DEPARTMENT_STORE_5F",
                           "buy": [["ITEM_X_SPECIAL", 8]], "sell": ["ITEM_NUGGET"]}],
                "logistics": ["Teach HM01 to Farfetch'd."]}"#,
        )
        .unwrap();
        pb.sections.push(sec);
        let dex = Dex::load();
        assert_eq!(validate(&pb, &dex), Vec::<String>::new());
        let md = render::render(&pb, &dex);
        assert!(
            md.contains("sell every Nugget; then buy X Special to 8."),
            "{md}"
        );
        assert!(md.contains("  - Teach HM01 to Farfetch'd."));
        assert!(md.contains("as the controller plays them"));
    }
}
