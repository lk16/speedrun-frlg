//! The renderer's condition simplifier: which conditions of `playbook.json` can never hold, or always
//! hold, with the current parameters. The optimiser switches a rule off with a threshold no run can
//! meet (`HP <= 0 %`, `Lv <= 0`, `HP >= 110 %`); `playbook.md` should not show those rules at all.
//!
//! Everything here is a statement about [`Engine::cond`] on the observations a run can produce (the
//! [`Domain`]): our lead is alive (1 <= HP <= max HP <= [`Domain::hp_max`]), its level is at most
//! [`Domain::level_max`], the starter is an accepted one (IVs and nature of the setup's target), and
//! battle-only facts (the foe, the last turn) are absent in the field. `tests::agrees_with_the_engine`
//! checks every simplification against the engine itself on random observations of that domain.
//!
//! Nothing here changes what the executors do: they keep evaluating the original rules.
use crate::data::Dex;

use super::engine::Engine;
use super::facts;
use super::schema::{Act, Cond, EncAct, EncRule, Num, Playbook, Rule};

/// How far past the highest planned level (`TrainerPlan::level`) the carry can get in the playbook's
/// scope. Generous on purpose: it only bounds `Lv <= n` and the max HP below.
pub const LEVEL_MARGIN: u32 = 5;

/// Where a condition is evaluated: in a battle (the foe and the last turn exist) or in the field
/// (trainer `pre` rules, section-end rules, hunts, branches, resets, `fight_if`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctx {
    Battle,
    Field,
}

/// The observations a run of this playbook can produce, as far as the simplifier uses them.
#[derive(Clone, Debug)]
pub struct Domain {
    /// The highest level the carry can have in scope.
    pub level_max: u32,
    /// An upper bound of the carry's max HP: its species at `level_max` with HP IV 31 and 255 HP EVs
    /// (`decompiled/src/pokemon.c` `CalculateMonStats`: (2 B + IV + EV / 4) L / 100 + L + 10).
    pub hp_max: f64,
    pub min_iv: [u32; 6],
    pub natures: Vec<String>,
}

/// The canonical false condition (`any` of nothing; [`Engine::cond`] gives false).
pub fn never() -> Cond {
    Cond::Any(vec![])
}

pub fn is_true(c: &Cond) -> bool {
    match c {
        Cond::Always => true,
        Cond::All(v) => v.is_empty(),
        _ => false,
    }
}

pub fn is_false(c: &Cond) -> bool {
    matches!(c, Cond::Any(v) if v.is_empty())
}

const IVS: [&str; 6] = ["hp", "atk", "def", "spe", "spa", "spd"];

impl Domain {
    pub fn of(pb: &Playbook, dex: &Dex) -> Domain {
        Self::upto(pb, dex, pb.sections.len())
    }

    /// The domain of section `i` (0-based) and the sections before it: the lead's level is bounded by the
    /// trainer plans' expected levels up to that section, not by the League's (a poison walk "to 99 HP",
    /// the off switch of the early sections, is a no-op while the lead's max HP stays below 99, but not
    /// for a Lv 55 carry). `i >= sections.len()` is the whole playbook.
    pub fn upto(pb: &Playbook, dex: &Dex, i: usize) -> Domain {
        let planned = pb
            .sections
            .iter()
            .take(i.saturating_add(1))
            .flat_map(|s| s.trainers.iter().filter_map(|t| t.level))
            .max()
            .unwrap_or(5);
        // A rule that tests a level above the plan's (round 2's `Lv >= 65` for Mewtwo, a mon that is not the
        // starter) says a mon of that level fights here.
        fn lit(c: &Cond, out: &mut f64) {
            match c {
                Cond::All(v) | Cond::Any(v) => v.iter().for_each(|c| lit(c, out)),
                Cond::Not(c) => lit(c, out),
                Cond::LevelGe(Num::Lit(n)) | Cond::LevelLe(Num::Lit(n)) => *out = out.max(*n),
                _ => {}
            }
        }
        let mut tested = 0.0f64;
        for t in pb
            .sections
            .iter()
            .take(i.saturating_add(1))
            .flat_map(|s| s.trainers.iter())
        {
            for r in t
                .pre
                .iter()
                .chain(t.default.iter())
                .chain(t.mons.iter().flat_map(|m| m.rules.iter()))
            {
                lit(&r.when, &mut tested);
            }
        }
        let level_max = (planned + LEVEL_MARGIN).max(tested as u32 + LEVEL_MARGIN);
        let sp = facts::species_at(dex, dex.id(&pb.starter), level_max);
        let base = dex.species[sp].base[0];
        let hp_max = ((2 * base + 31 + 255 / 4) * level_max / 100 + level_max + 10) as f64;
        Domain {
            level_max,
            hp_max,
            min_iv: pb.setup.starter.min_iv,
            natures: pb.setup.starter.natures.clone(),
        }
    }

    /// A leaf's value on every observation of the domain, if it is fixed.
    fn leaf(&self, e: &Engine, c: &Cond, ctx: Ctx) -> Option<bool> {
        let battle_only = matches!(
            c,
            Cond::FoeBarLe(_)
                | Cond::FoeBarGt(_)
                | Cond::FoeColor(_)
                | Cond::FoeStatus(_)
                | Cond::FoeLevelGe(_)
                | Cond::FoeTurnGe(_)
                | Cond::FoeTurnLt(_)
                | Cond::FoeUsed(_)
                | Cond::MovedFirst
                | Cond::CritTaken
                | Cond::CritDealt
                | Cond::Missed
                | Cond::FoeMissed
                | Cond::SuperEffective
                | Cond::NotVeryEffective
                | Cond::FoeSuperEffective
                | Cond::FoeNotVeryEffective
                | Cond::Trainer(_)
        );
        if battle_only && ctx == Ctx::Field {
            return Some(false);
        }
        let v = |n| e.num(n);
        let lv = self.level_max as f64;
        match c {
            // 1 <= HP <= max HP <= hp_max.
            Cond::HpLe(n) if v(n) < 1.0 => Some(false),
            Cond::HpLe(n) if v(n) >= self.hp_max => Some(true),
            Cond::HpGe(n) if v(n) <= 1.0 => Some(true),
            Cond::HpGe(n) if v(n) > self.hp_max => Some(false),
            // 0 < HP / max HP <= 1.
            Cond::HpFracLe(n) if v(n) <= 0.0 => Some(false),
            Cond::HpFracLe(n) if v(n) >= 1.0 => Some(true),
            Cond::HpFracGe(n) if v(n) <= 0.0 => Some(true),
            Cond::HpFracGe(n) if v(n) > 1.0 => Some(false),
            Cond::LevelLe(n) if v(n) < 1.0 => Some(false),
            Cond::LevelLe(n) if v(n) >= lv => Some(true),
            Cond::LevelGe(n) if v(n) <= 1.0 => Some(true),
            Cond::LevelGe(n) if v(n) > lv => Some(false),
            Cond::TimerGe(n) if v(n) <= 0.0 => Some(true),
            Cond::TimerLe(n) if v(n) < 0.0 => Some(false),
            Cond::HaveGe { n: 0, .. } => Some(true),
            Cond::FoeTurnGe(0) => Some(true),
            Cond::FoeTurnLt(n) if v(n) <= 0.0 => Some(false),
            Cond::FoeLevelGe(0) => Some(true),
            // The eyeballed bar is 0.0..=1.0.
            Cond::FoeBarLe(n) if v(n) >= 1.0 => Some(true),
            Cond::FoeBarLe(n) if v(n) < 0.0 => Some(false),
            Cond::FoeBarGt(n) if v(n) >= 1.0 => Some(false),
            Cond::FoeBarGt(n) if v(n) < 0.0 => Some(true),
            Cond::IvGe { stat, v: n } => {
                let i = IVS.iter().position(|s| s == stat)?;
                if v(n) <= self.min_iv[i] as f64 {
                    Some(true)
                } else if v(n) > 31.0 {
                    Some(false)
                } else {
                    None
                }
            }
            Cond::Nature(list) => {
                if self.natures.iter().all(|n| list.contains(n)) {
                    Some(true)
                } else if self.natures.iter().all(|n| !list.contains(n)) {
                    Some(false)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// An equivalent condition (on the domain): constants folded, `always` for true, [`never`] for
    /// false, no nested `all` of one or `not not`.
    pub fn cond(&self, e: &Engine, c: &Cond, ctx: Ctx) -> Cond {
        match c {
            Cond::Always => Cond::Always,
            Cond::All(v) => {
                let mut out: Vec<Cond> = vec![];
                for c in v {
                    let s = self.cond(e, c, ctx);
                    if is_false(&s) {
                        return never();
                    }
                    if is_true(&s) || out.contains(&s) {
                        continue;
                    }
                    match s {
                        Cond::All(w) => {
                            for x in w {
                                if !out.contains(&x) {
                                    out.push(x);
                                }
                            }
                        }
                        s => out.push(s),
                    }
                }
                match out.len() {
                    0 => Cond::Always,
                    1 => out.pop().unwrap(),
                    _ => Cond::All(out),
                }
            }
            Cond::Any(v) => {
                let mut out: Vec<Cond> = vec![];
                for c in v {
                    let s = self.cond(e, c, ctx);
                    if is_true(&s) {
                        return Cond::Always;
                    }
                    if is_false(&s) || out.contains(&s) {
                        continue;
                    }
                    out.push(s);
                }
                match out.len() {
                    0 => never(),
                    1 => out.pop().unwrap(),
                    _ => Cond::Any(out),
                }
            }
            Cond::Not(c) => {
                let s = self.cond(e, c, ctx);
                if is_true(&s) {
                    never()
                } else if is_false(&s) {
                    Cond::Always
                } else if let Cond::Not(inner) = s {
                    *inner
                } else {
                    Cond::Not(Box::new(s))
                }
            }
            leaf => match self.leaf(e, leaf, ctx) {
                Some(true) => Cond::Always,
                Some(false) => never(),
                None => leaf.clone(),
            },
        }
    }

    /// `a` holds only where `b` holds (sound, not complete: `false` means "not shown").
    pub fn implies(&self, e: &Engine, a: &Cond, b: &Cond) -> bool {
        if a == b || is_true(b) || is_false(a) {
            return true;
        }
        let num = |x, y| (e.num(x), e.num(y));
        let leaf = match (a, b) {
            (Cond::HpLe(x), Cond::HpLe(y))
            | (Cond::HpFracLe(x), Cond::HpFracLe(y))
            | (Cond::LevelLe(x), Cond::LevelLe(y))
            | (Cond::TimerLe(x), Cond::TimerLe(y)) => {
                let (x, y) = num(x, y);
                x <= y
            }
            (Cond::HpGe(x), Cond::HpGe(y))
            | (Cond::HpFracGe(x), Cond::HpFracGe(y))
            | (Cond::LevelGe(x), Cond::LevelGe(y))
            | (Cond::TimerGe(x), Cond::TimerGe(y)) => {
                let (x, y) = num(x, y);
                x >= y
            }
            _ => false,
        };
        leaf || match a {
            Cond::All(v) => v.iter().any(|x| self.implies(e, x, b)),
            Cond::Any(v) => v.iter().all(|x| self.implies(e, x, b)),
            _ => false,
        } || match b {
            Cond::All(w) => w.iter().all(|y| self.implies(e, a, y)),
            Cond::Any(w) => w.iter().any(|y| self.implies(e, a, y)),
            _ => false,
        }
    }

    /// A field action that never does anything on the domain: a poison walk down to at least the
    /// largest max HP (`liam_steer_hp` 99 = off). [`Engine::field_action`] falls through it (since
    /// 2026-12-01), so a field list drops the rule.
    pub fn noop(&self, e: &Engine, a: &Act) -> bool {
        matches!(a, Act::PoisonWalk(n) if e.num(n) >= self.hp_max)
    }

    /// The rules that can ever be the first match, with simplified conditions: the first match of the
    /// result is the first match of `rules` on every observation of the domain (so [`Engine::first`]
    /// and [`Engine::field_action`] decide the same). A rule whose condition is false goes; so does
    /// one whose condition implies an earlier rule's; an always-true rule ends the list.
    pub fn rules(&self, e: &Engine, rules: &[Rule], ctx: Ctx) -> Vec<Rule> {
        self.rules_idx(e, rules, ctx)
            .into_iter()
            .map(|(_, r)| r)
            .collect()
    }

    /// [`Domain::rules`] with each kept rule's index in `rules` (the others are off or unreachable).
    ///
    /// Field lists ([`Engine::field_action`]): a matching rule whose action cannot act (an item not in
    /// the bag, a poison walk at its target) falls through, so only an earlier rule whose action always
    /// acts (not an item, not a walk) can shadow a later one or end the list, and a no-op walk goes.
    pub fn rules_idx(&self, e: &Engine, rules: &[Rule], ctx: Ctx) -> Vec<(usize, Rule)> {
        let mut out: Vec<(usize, Rule)> = vec![];
        let always_acts =
            |a: &Act| ctx == Ctx::Battle || !matches!(a, Act::Item(_) | Act::PoisonWalk(_));
        for (i, r) in rules.iter().enumerate() {
            let when = self.cond(e, &r.when, ctx);
            if is_false(&when)
                || (ctx == Ctx::Field && self.noop(e, &r.then))
                || out
                    .iter()
                    .any(|(_, k)| always_acts(&k.then) && self.implies(e, &when, &k.when))
            {
                continue;
            }
            let end = is_true(&when) && always_acts(&r.then);
            out.push((
                i,
                Rule {
                    when,
                    then: r.then.clone(),
                    note: r.note.clone(),
                },
            ));
            if end {
                break;
            }
        }
        out
    }

    /// The encounter rules of a section that can decide for `species`, simplified the same way
    /// ([`Engine::encounter`] gives the same decision on the result). A `catch` falls through once the
    /// species is owned, so it never ends the list; a `fight` keeps its simplified battle rules.
    pub fn encounters(&self, e: &Engine, rules: &[EncRule], species: &str) -> Vec<EncRule> {
        let mut out: Vec<EncRule> = vec![];
        for r in rules
            .iter()
            .filter(|r| r.species == "*" || r.species == species)
        {
            let when = self.cond(e, &r.when, Ctx::Battle);
            if is_false(&when) {
                continue;
            }
            let catch = matches!(r.act, EncAct::Catch(_));
            // An earlier rule that always wins where this one holds (a catch does not: it may pass).
            let shadowed = out
                .iter()
                .any(|k| !matches!(k.act, EncAct::Catch(_)) && self.implies(e, &when, &k.when));
            if shadowed {
                continue;
            }
            let act = match &r.act {
                EncAct::Fight { rules } => EncAct::Fight {
                    rules: self.rules(e, rules, Ctx::Battle),
                },
                EncAct::Catch(c) => {
                    let mut c = c.clone();
                    c.rules = self.rules(e, &c.rules, Ctx::Battle);
                    EncAct::Catch(c)
                }
                EncAct::Run => EncAct::Run,
            };
            let end = is_true(&when) && !catch;
            out.push(EncRule {
                species: r.species.clone(),
                when,
                act,
                note: r.note.clone(),
            });
            if end {
                break;
            }
        }
        // Trailing runs say nothing: no match is a run too.
        while out.last().is_some_and(|r| matches!(r.act, EncAct::Run)) {
            out.pop();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::engine::EncDecision;
    use super::super::obs::{BattleObs, MonObs, Obs, StarterObs, TurnObs};
    use super::super::schema::Section;
    use super::*;

    /// A small xorshift: the test needs reproducible variety, not quality.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn upto(&mut self, n: u64) -> u64 {
            self.next() % n.max(1)
        }
        fn range(&mut self, lo: i64, hi: i64) -> i64 {
            lo + self.upto((hi - lo + 1) as u64) as i64
        }
        fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
            &v[self.upto(v.len() as u64) as usize]
        }
        fn coin(&mut self) -> bool {
            self.next() & 1 == 1
        }
    }

    const MOVES: [&str; 8] = [
        "MOVE_TACKLE",
        "MOVE_TAIL_WHIP",
        "MOVE_BUBBLE",
        "MOVE_WATER_GUN",
        "MOVE_WITHDRAW",
        "MOVE_MEGA_KICK",
        "MOVE_BITE",
        "MOVE_POISON_STING",
    ];
    const ITEMS: [&str; 4] = [
        "ITEM_POTION",
        "ITEM_ANTIDOTE",
        "ITEM_POKE_BALL",
        "ITEM_REPEL",
    ];
    const SPECIES: [&str; 8] = [
        "SPECIES_SPEAROW",
        "SPECIES_CATERPIE",
        "SPECIES_WEEDLE",
        "SPECIES_PIDGEY",
        "SPECIES_RATTATA",
        "SPECIES_ONIX",
        "SPECIES_GEODUDE",
        "SPECIES_SQUIRTLE",
    ];

    /// A random observation of the domain (values near the playbook's thresholds included).
    fn obs(r: &mut Rng, d: &Domain, pb: &Playbook, battle: bool) -> Obs {
        let max_hp = r.range(10, d.hp_max as i64) as i32;
        let hp = match r.upto(4) {
            0 => 1,
            1 => max_hp,
            _ => r.range(1, max_hp as i64) as i32,
        };
        let status = r.pick(&["none", "none", "poison", "paralysis"]).to_string();
        let mut moves = vec![];
        for m in MOVES {
            if r.coin() {
                moves.push((m.to_string(), r.range(0, 35) as u32));
            }
        }
        let me = MonObs {
            species: "SPECIES_SQUIRTLE".into(),
            level: r.range(1, d.level_max as i64) as u32,
            hp,
            max_hp,
            status,
            stats: [0; 5].map(|_| r.range(5, 70) as i32),
            moves,
        };
        let mut ivs = [0u32; 6];
        for (i, v) in ivs.iter_mut().enumerate() {
            *v = r.range(d.min_iv[i] as i64, 31) as u32;
        }
        let trainers: Vec<&String> = pb
            .sections
            .iter()
            .flat_map(|s| s.trainers.iter().map(|t| &t.trainer))
            .collect();
        let battle = battle.then(|| BattleObs {
            trainer: if r.coin() {
                Some((*r.pick(&trainers)).clone())
            } else {
                None
            },
            foe_species: r.pick(&SPECIES).to_string(),
            foe_level: r.range(2, 25) as u32,
            foe_status: r.pick(&["none", "poison"]).to_string(),
            foe_bar_px: r.range(1, 48) as u32,
            foe_turns: r.range(0, 5) as u32,
            turn: r.range(0, 8) as u32,
            active: 0,
            last: r.coin().then(|| TurnObs {
                moved_first: r.coin(),
                my_move: Some(r.pick(&MOVES).to_string()),
                foe_move: Some(r.pick(&MOVES).to_string()),
                crit_dealt: r.coin(),
                crit_taken: r.coin(),
                missed: r.coin(),
                foe_missed: r.coin(),
                super_effective: r.coin(),
                not_very_effective: r.coin(),
                foe_super_effective: r.coin(),
                foe_not_very_effective: r.coin(),
            }),
            balls_thrown: r.range(0, 3) as u32,
            stages: [0; 7],
            foe_stages: [0; 7],
        });
        Obs {
            timer_s: r.range(0, 3000) as f64,
            tid: None,
            starter: StarterObs {
                nature: r.pick(&d.natures).clone(),
                ivs,
            },
            party: vec![me],
            bag: ITEMS
                .iter()
                .map(|i| (i.to_string(), r.range(0, 3) as u32))
                .collect(),
            money: 0,
            owned: SPECIES
                .iter()
                .filter(|_| r.coin())
                .map(|s| s.to_string())
                .collect(),
            lost: if r.coin() {
                vec!["TRAINER_RIVAL_OAKS_LAB_BULBASAUR".into()]
            } else {
                vec![]
            },
            battle,
        }
    }

    /// Every rule list of a section with its context.
    fn lists(sec: &Section) -> Vec<(&[Rule], Ctx)> {
        let mut v: Vec<(&[Rule], Ctx)> = vec![(&sec.field, Ctx::Field)];
        for t in &sec.trainers {
            v.push((&t.pre, Ctx::Field));
            v.push((&t.default, Ctx::Battle));
            v.extend(t.mons.iter().map(|m| (m.rules.as_slice(), Ctx::Battle)));
        }
        for h in &sec.hunts {
            v.push((&h.pre, Ctx::Field));
        }
        for r in &sec.encounters {
            match &r.act {
                EncAct::Fight { rules } => v.push((rules, Ctx::Battle)),
                EncAct::Catch(c) => v.push((&c.rules, Ctx::Battle)),
                EncAct::Run => {}
            }
        }
        v
    }

    /// The simplifier's answers are the engine's: every condition, rule list (first match and field
    /// action) and encounter chain of the committed playbook, on random observations of the domain;
    /// the playbook is also re-run with every parameter at 0 and at 1.1 x its value, so that each
    /// fold (`<= 0`, `>= 110 %`) is exercised whatever the optimiser chose.
    #[test]
    fn agrees_with_the_engine() {
        let dex = Dex::load();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let json = std::fs::read_to_string(root.join(super::super::PLAYBOOK_JSON)).unwrap();
        let base = super::super::parse(&json).unwrap();
        let mut variants = vec![base.clone()];
        for f in [0.0, 1.1, 100.0] {
            let mut p = base.clone();
            p.params.values_mut().for_each(|v| *v *= f);
            variants.push(p);
        }
        let mut r = Rng(0x9e37_79b9_7f4a_7c15);
        let mut folded = 0;
        for pb in &variants {
            let e = Engine::new(pb, &dex);
            for (si, sec) in pb.sections.iter().enumerate() {
                let d = Domain::upto(pb, &dex, si);
                let mut conds: Vec<(&Cond, Ctx)> = vec![];
                for (rules, ctx) in lists(sec) {
                    let s = d.rules(&e, rules, ctx);
                    folded += rules.len() - s.len();
                    for _ in 0..300 {
                        let o = obs(&mut r, &d, pb, ctx == Ctx::Battle);
                        if ctx == Ctx::Battle {
                            let a = e.first(rules, &o).map(|r| &r.then);
                            let b = e.first(&s, &o).map(|r| &r.then);
                            assert_eq!(a, b, "{}: first match of {rules:?}", sec.id);
                        }
                        if ctx == Ctx::Field {
                            assert_eq!(e.field_action(rules, &o), e.field_action(&s, &o));
                        }
                    }
                    conds.extend(rules.iter().map(|r| (&r.when, ctx)));
                }
                conds.extend(sec.encounters.iter().map(|r| (&r.when, Ctx::Battle)));
                conds.extend(sec.resets.iter().map(|r| (&r.when, Ctx::Field)));
                conds.extend(sec.branches.iter().map(|b| (&b.when, Ctx::Field)));
                conds.extend(sec.hunts.iter().map(|h| (&h.when, Ctx::Field)));
                conds.extend(
                    sec.trainers
                        .iter()
                        .filter_map(|t| t.fight_if.as_ref().map(|c| (c, Ctx::Field))),
                );
                for (c, ctx) in conds {
                    let s = d.cond(&e, c, ctx);
                    for _ in 0..200 {
                        let o = obs(&mut r, &d, pb, ctx == Ctx::Battle);
                        assert_eq!(e.cond(c, &o), e.cond(&s, &o), "{c:?} -> {s:?}");
                    }
                }
                // Encounter chains: the same decision per species.
                for sp in SPECIES {
                    let s = d.encounters(&e, &sec.encounters, sp);
                    let simple = Section {
                        encounters: s,
                        ..sec.clone()
                    };
                    for _ in 0..200 {
                        let mut o = obs(&mut r, &d, pb, true);
                        o.battle.as_mut().unwrap().foe_species = sp.into();
                        o.battle.as_mut().unwrap().trainer = None;
                        // The inner battle rules are checked as rule lists above.
                        let norm = match e.encounter(sec, &o) {
                            EncDecision::Fight(rules) => {
                                EncDecision::Fight(d.rules(&e, &rules, Ctx::Battle))
                            }
                            EncDecision::Catch(mut c) => {
                                c.rules = d.rules(&e, &c.rules, Ctx::Battle);
                                EncDecision::Catch(c)
                            }
                            EncDecision::Run => EncDecision::Run,
                        };
                        assert_eq!(norm, e.encounter(&simple, &o), "{} {sp}", sec.id);
                    }
                }
            }
        }
        assert!(folded > 0, "the test exercised no fold");
    }

    /// The switches the optimiser uses read as constants.
    #[test]
    fn disabled_thresholds_fold() {
        let dex = Dex::load();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let json = std::fs::read_to_string(root.join(super::super::PLAYBOOK_JSON)).unwrap();
        let pb = super::super::parse(&json).unwrap();
        let e = Engine::new(&pb, &dex);
        // The early sections' domain (to Misty): their poison-walk off switch "to 99 HP" folds there;
        // the whole playbook's domain (a League carry over 99 HP) must not fold it.
        let misty = pb.sections.iter().position(|s| s.until == "misty").unwrap();
        assert!(
            !Domain::of(&pb, &dex).noop(&e, &Act::PoisonWalk(super::super::schema::Num::Lit(99.0)))
        );
        let d = Domain::upto(&pb, &dex, misty);
        let c = |s: &str| -> Cond { serde_json::from_str(s).unwrap() };
        for s in [
            r#"{"level_le": 0}"#,
            r#"{"hp_frac_le": 0}"#,
            r#"{"hp_frac_ge": 1.1}"#,
            r#"{"hp_le": 0}"#,
            r#"{"all": ["torrent", {"hp_le": 0}]}"#,
        ] {
            assert!(is_false(&d.cond(&e, &c(s), Ctx::Battle)), "{s}");
        }
        for s in [
            r#"{"hp_frac_le": 1}"#,
            r#"{"hp_frac_ge": 0}"#,
            r#"{"any": [{"hp_frac_le": 1}, "torrent"]}"#,
            r#"{"not": {"level_le": 0}}"#,
        ] {
            assert!(is_true(&d.cond(&e, &c(s), Ctx::Battle)), "{s}");
        }
        assert_eq!(
            d.cond(
                &e,
                &c(r#"{"all": [{"not": {"status": "poison"}}, {"hp_frac_ge": 0}]}"#),
                Ctx::Battle
            ),
            c(r#"{"not": {"status": "poison"}}"#)
        );
        assert!(d.noop(&e, &Act::PoisonWalk(super::super::schema::Num::Lit(99.0))));
        assert!(!d.noop(&e, &Act::PoisonWalk(super::super::schema::Num::Lit(11.0))));
    }
}
