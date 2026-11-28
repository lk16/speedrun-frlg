//! The rule engine: one decision from a [`Playbook`] and an [`Obs`]. Both executors call these
//! functions and nothing else decides. Rules are tried in order and the first whose condition holds
//! wins. Static game data (move power, PP) comes from the [`Dex`]; the battle comes only from the
//! observation.
use crate::data::Dex;

use super::obs::Obs;
use super::schema::{
    Act, CatchPlan, Cond, EncAct, Hunt, Num, Playbook, Rule, Section, TrainerPlan,
};

#[derive(Clone, Copy)]
pub struct Engine<'a> {
    pub pb: &'a Playbook,
    pub dex: &'a Dex,
}

/// What to do with a wild encounter, decided once when it appears.
#[derive(Clone, Debug, PartialEq)]
pub enum EncDecision {
    Run,
    Fight(Vec<Rule>),
    Catch(CatchPlan),
}

/// What one battle remembers between turns (the human's own memory of it).
#[derive(Clone, Debug, Default)]
pub struct BattleMem {
    pub last_move: Option<String>,
    pub balls: u32,
}

/// The stage names of [`Cond::StageGe`] / [`Cond::StageLe`], in `BattleObs::stages` order.
pub const STAGES: [&str; 7] = ["atk", "def", "spe", "spa", "spd", "acc", "eva"];

fn stage_index(stat: &str) -> usize {
    STAGES
        .iter()
        .position(|s| *s == stat)
        .unwrap_or_else(|| panic!("playbook: unknown stage {stat}"))
}

impl BattleMem {
    /// Record the action taken (call after every choice).
    pub fn note(&mut self, a: &Act) {
        match a {
            Act::Move(m) => self.last_move = Some(m.clone()),
            Act::Ball(_) => self.balls += 1,
            _ => {}
        }
    }
}

/// `true` for `"*"` or an exact name.
fn matches(pat: &str, name: &str) -> bool {
    pat == "*" || pat == name
}

const STATS: [&str; 5] = ["atk", "def", "spe", "spa", "spd"];
const IVS: [&str; 6] = ["hp", "atk", "def", "spe", "spa", "spd"];

impl<'a> Engine<'a> {
    pub fn new(pb: &'a Playbook, dex: &'a Dex) -> Self {
        Engine { pb, dex }
    }

    /// A number's value. An unknown parameter is a playbook bug: it panics (the load test catches it).
    pub fn num(&self, n: &Num) -> f64 {
        match n {
            Num::Lit(v) => *v,
            Num::Param { param } => *self
                .pb
                .params
                .get(param)
                .unwrap_or_else(|| panic!("playbook: unknown param {param}")),
        }
    }

    pub fn cond(&self, c: &Cond, o: &Obs) -> bool {
        let me = o.me();
        let b = o.battle.as_ref();
        let last = b.and_then(|b| b.last.as_ref());
        match c {
            Cond::Always => true,
            Cond::All(v) => v.iter().all(|c| self.cond(c, o)),
            Cond::Any(v) => v.iter().any(|c| self.cond(c, o)),
            Cond::Not(c) => !self.cond(c, o),
            Cond::HpLe(n) => me.is_some_and(|m| m.hp as f64 <= self.num(n)),
            Cond::HpGe(n) => me.is_some_and(|m| m.hp as f64 >= self.num(n)),
            Cond::HpFracLe(n) => {
                me.is_some_and(|m| m.hp as f64 <= self.num(n) * m.max_hp.max(1) as f64)
            }
            Cond::HpFracGe(n) => {
                me.is_some_and(|m| m.hp as f64 >= self.num(n) * m.max_hp.max(1) as f64)
            }
            Cond::Torrent => me.is_some_and(|m| m.hp > 0 && m.hp <= m.max_hp / 3),
            Cond::Status(s) => me.is_some_and(|m| &m.status == s),
            Cond::FoeBarLe(n) => b.is_some_and(|b| b.foe_bar() <= self.num(n) + 1e-9),
            Cond::FoeBarGt(n) => b.is_some_and(|b| b.foe_bar() > self.num(n) + 1e-9),
            Cond::FoeColor(c) => b.is_some_and(|b| b.foe_color().name() == c),
            Cond::FoeStatus(s) => b.is_some_and(|b| &b.foe_status == s),
            Cond::FoeLevelGe(l) => b.is_some_and(|b| b.foe_level >= *l),
            Cond::FoeTurnGe(t) => b.is_some_and(|b| b.foe_turns >= *t),
            Cond::FoeTurnLt(n) => b.is_some_and(|b| (b.foe_turns as f64) < self.num(n)),
            Cond::FoeUsed(m) => last.is_some_and(|l| l.foe_move.as_deref() == Some(m)),
            Cond::MovedFirst => last.is_some_and(|l| l.moved_first),
            Cond::CritTaken => last.is_some_and(|l| l.crit_taken),
            Cond::CritDealt => last.is_some_and(|l| l.crit_dealt),
            Cond::Missed => last.is_some_and(|l| l.missed),
            Cond::FoeMissed => last.is_some_and(|l| l.foe_missed),
            Cond::SuperEffective => last.is_some_and(|l| l.super_effective),
            Cond::NotVeryEffective => last.is_some_and(|l| l.not_very_effective),
            Cond::FoeSuperEffective => last.is_some_and(|l| l.foe_super_effective),
            Cond::FoeNotVeryEffective => last.is_some_and(|l| l.foe_not_very_effective),
            Cond::HaveGe { item, n } => o.have(item) >= *n,
            Cond::PartyAlive(sp) => {
                let act = b.map_or(0, |b| b.active);
                o.party
                    .iter()
                    .enumerate()
                    .any(|(i, m)| i != act && &m.species == sp && m.hp > 0)
            }
            Cond::Owned(s) => o.owns(s),
            Cond::TimerGe(n) => o.timer_s >= self.num(n),
            Cond::TimerLe(n) => o.timer_s <= self.num(n),
            Cond::LevelGe(l) => me.is_some_and(|m| m.level as f64 >= self.num(l)),
            Cond::LevelLe(l) => me.is_some_and(|m| m.level as f64 <= self.num(l)),
            Cond::StatGe { stat, v } => {
                let i = STATS
                    .iter()
                    .position(|s| s == stat)
                    .unwrap_or_else(|| panic!("playbook: unknown stat {stat}"));
                me.is_some_and(|m| m.stats[i] as f64 >= self.num(v))
            }
            Cond::IvGe { stat, v } => {
                let i = IVS
                    .iter()
                    .position(|s| s == stat)
                    .unwrap_or_else(|| panic!("playbook: unknown IV {stat}"));
                o.starter.ivs[i] as f64 >= self.num(v)
            }
            Cond::Nature(v) => v.iter().any(|n| n == &o.starter.nature),
            Cond::PpLe { mv, n } => me.is_some_and(|m| {
                m.moves
                    .iter()
                    .find(|(x, _)| x == mv)
                    .is_none_or(|(_, pp)| pp <= n)
            }),
            Cond::StageGe { stat, n } => {
                b.is_some_and(|b| b.stages[stage_index(stat)] as i32 >= *n)
            }
            Cond::StageLe { stat, n } => {
                b.is_some_and(|b| b.stages[stage_index(stat)] as i32 <= *n)
            }
            Cond::FoeStageGe { stat, n } => {
                b.is_some_and(|b| b.foe_stages[stage_index(stat)] as i32 >= *n)
            }
            Cond::Trainer(t) => b.is_some_and(|b| b.trainer.as_deref() == Some(t)),
            Cond::Lost(t) => o.lost.iter().any(|x| x == t),
        }
    }

    /// The first rule whose condition holds.
    pub fn first<'r>(&self, rules: &'r [Rule], o: &Obs) -> Option<&'r Rule> {
        rules.iter().find(|r| self.cond(&r.when, o))
    }

    pub fn section(&self, id: &str) -> Option<&'a Section> {
        self.pb.sections.iter().find(|s| s.id == id)
    }

    /// The section a checkpoint (`until`) of the route belongs to: the first section whose `until`
    /// is at or after the stage, given the executor's stage order.
    pub fn section_index_for(&self, stage_order: &[&str], stage: &str) -> Option<usize> {
        let at = stage_order.iter().position(|s| *s == stage)?;
        self.pb.sections.iter().position(|sec| {
            stage_order
                .iter()
                .position(|s| *s == sec.until)
                .is_some_and(|u| u >= at)
        })
    }

    /// A wild encounter appeared (its species and level are in `o.battle`).
    pub fn encounter(&self, sec: &Section, o: &Obs) -> EncDecision {
        self.encounter_rule(sec, o).unwrap_or(EncDecision::Run)
    }

    /// [`Self::encounter`], with `None` when no rule matches (the species is run from, or, in a
    /// `controller_fallback` section, left to the old controller).
    pub fn encounter_rule(&self, sec: &Section, o: &Obs) -> Option<EncDecision> {
        let b = o.battle.as_ref()?;
        for r in &sec.encounters {
            if !matches(&r.species, &b.foe_species) || !self.cond(&r.when, o) {
                continue;
            }
            return Some(match &r.act {
                EncAct::Run => EncDecision::Run,
                EncAct::Fight { rules } => EncDecision::Fight(rules.clone()),
                // "Catch if we don't have one": an owned species falls through to the next rule.
                EncAct::Catch(c) if !o.owns(&b.foe_species) => EncDecision::Catch(c.clone()),
                EncAct::Catch(_) => continue,
            });
        }
        None
    }

    /// One action menu of a wild battle.
    pub fn wild_action(&self, d: &EncDecision, o: &Obs, mem: &BattleMem) -> Act {
        match d {
            EncDecision::Run => Act::Run,
            EncDecision::Fight(rules) => {
                let a = self
                    .first(rules, o)
                    .map(|r| r.then.clone())
                    .unwrap_or(Act::Repeat);
                self.resolve(a, o, mem)
            }
            EncDecision::Catch(c) => {
                let b = o.battle.as_ref().expect("wild action outside a battle");
                if mem.balls as f64 >= self.num(&c.max_balls) || o.have(&c.ball) == 0 {
                    return Act::Run;
                }
                if let Some(r) = self.first(&c.rules, o) {
                    return self.resolve(r.then.clone(), o, mem);
                }
                if let Some(w) = &c.weaken {
                    if b.foe_bar() > self.num(&c.throw_below) + 1e-9 {
                        return self.resolve(Act::Move(w.clone()), o, mem);
                    }
                }
                Act::Ball(c.ball.clone())
            }
        }
    }

    pub fn trainer<'s>(&self, sec: &'s Section, trainer: &str) -> Option<&'s TrainerPlan> {
        sec.trainers.iter().find(|t| t.trainer == trainer)
    }

    /// Fight an optional trainer? (A trainer the playbook does not list is fought: the route walks
    /// into it.)
    pub fn fight_trainer(&self, sec: &Section, trainer: &str, o: &Obs) -> bool {
        match self.trainer(sec, trainer) {
            Some(t) if t.optional => t.fight_if.as_ref().is_none_or(|c| self.cond(c, o)),
            _ => true,
        }
    }

    /// One action menu of a trainer battle.
    pub fn trainer_action(&self, sec: &Section, trainer: &str, o: &Obs, mem: &BattleMem) -> Act {
        let b = o.battle.as_ref().expect("trainer action outside a battle");
        let plan = self.trainer(sec, trainer);
        let rules: &[Rule] = plan
            .and_then(|t| {
                t.mons
                    .iter()
                    .find(|m| matches(&m.species, &b.foe_species))
                    .map(|m| m.rules.as_slice())
                    .or(Some(t.default.as_slice()))
            })
            .unwrap_or(&[]);
        let a = self
            .first(rules, o)
            .map(|r| r.then.clone())
            .unwrap_or(Act::Repeat);
        self.resolve(a, o, mem)
    }

    /// Field rules: the first matching rule whose action does something, if any (the executor applies it
    /// and asks again). A matching rule that cannot act falls through to the next one: an item the bag
    /// does not hold, or a poison walk already at (or below) its target HP. Before 2026-12-01 such a rule
    /// ended the list, so "poisoned: walk down to 99 HP" (the off setting) hid the Antidote and the Potion
    /// after it, and Brock's Antidote after the walk to 11 HP was never reached.
    pub fn field_action(&self, rules: &[Rule], o: &Obs) -> Option<Act> {
        rules
            .iter()
            .filter(|r| self.cond(&r.when, o))
            .find_map(|r| match &r.then {
                Act::Item(i) if o.have(i) == 0 => None,
                Act::PoisonWalk(n) => o
                    .me()
                    .filter(|m| m.status == "poison" && m.hp as f64 > self.num(n))
                    .map(|_| r.then.clone()),
                a => Some(a.clone()),
            })
    }

    /// The section's reset rules at its end.
    pub fn reset(&self, sec: &Section, o: &Obs) -> Option<String> {
        sec.resets
            .iter()
            .find(|r| self.cond(&r.when, o))
            .map(|r| r.reason.clone())
    }

    /// Take the route choice `name` of the section now? (No such branch: no.)
    pub fn branch(&self, sec: &Section, name: &str, o: &Obs) -> bool {
        sec.branches
            .iter()
            .any(|b| b.name == name && self.cond(&b.when, o))
    }

    /// The hunt to do now, if any: its condition holds and a target is not owned yet.
    pub fn hunt<'s>(&self, sec: &'s Section, o: &Obs) -> Option<&'s Hunt> {
        sec.hunts
            .iter()
            .find(|h| self.cond(&h.when, o) && (h.full || h.species.iter().any(|s| !o.owns(s))))
    }

    /// A move's base power with STAB and the type chart against the foe on the field (static data
    /// a human knows: the foe's species is on screen), x10 to keep it an integer.
    fn power(&self, mv: &str, o: &Obs) -> u32 {
        let Some(&i) = self.dex.move_index(mv) else {
            return 0;
        };
        let m = &self.dex.moves[i];
        let mut p = m.power as f64;
        if let Some(me) = o.me() {
            if self.dex.has_species(&me.species) {
                let t = self.dex.species[self.dex.id(&me.species)].types;
                if t.0 == m.mtype || t.1 == m.mtype {
                    p *= 1.5;
                }
            }
        }
        if let Some(b) = o
            .battle
            .as_ref()
            .filter(|b| self.dex.has_species(&b.foe_species))
        {
            p *= self
                .dex
                .eff(m.mtype, self.dex.species[self.dex.id(&b.foe_species)].types);
        }
        (p * 10.0) as u32
    }

    /// Make an action executable with what the human sees: a move must be known and have PP, an item
    /// must be in the bag. Otherwise the fallback: repeat the last move, then the strongest damaging
    /// move with PP, then run (a wild battle) or Struggle's menu (the executor's problem).
    pub fn resolve(&self, a: Act, o: &Obs, mem: &BattleMem) -> Act {
        let Some(me) = o.me() else {
            return a;
        };
        let usable = |m: &str| me.moves.iter().any(|(x, pp)| x == m && *pp > 0);
        match a {
            Act::Move(ref m) if usable(m) => a,
            Act::Item(ref i) | Act::Ball(ref i) if o.have(i) > 0 => a,
            Act::Run | Act::Switch(_) | Act::Reset(_) => a,
            Act::SwitchTo(ref sp) if self.cond(&Cond::PartyAlive(sp.clone()), o) => a,
            _ => {
                // Only a damaging last move is repeated: after Disable took Eevee's Quick Attack the
                // strongest-move fallback picked Growl (power 0), and repeating it played Growl for
                // 20 turns after the Disable ended (ext-R, fin-b-s114 Grunt 12).
                if let Some(m) = mem
                    .last_move
                    .as_ref()
                    .filter(|m| usable(m) && self.power(m, o) > 0)
                {
                    return Act::Move(m.clone());
                }
                me.moves
                    .iter()
                    .filter(|(_, pp)| *pp > 0)
                    .max_by_key(|(m, _)| self.power(m, o))
                    .map(|(m, _)| Act::Move(m.clone()))
                    .unwrap_or(Act::Run)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::obs::{BattleObs, MonObs, TurnObs};
    use super::*;

    /// Every stage of the controller's route belongs to exactly the section whose `until` is the
    /// first at or after it, and the committed playbook's sections end in route order up to the
    /// last stage (`playbook/EXTEND.md`, the sections table).
    #[test]
    fn sections_cover_the_route_in_order() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let pb = crate::playbook::parse(
            &std::fs::read_to_string(root.join(crate::playbook::PLAYBOOK_JSON)).unwrap(),
        )
        .unwrap();
        let dex = Dex::load();
        let e = Engine::new(&pb, &dex);
        let stages = crate::play::legs::stages();
        let order: Vec<&str> = stages.iter().map(|s| s.name).collect();
        let ends: Vec<usize> =
            pb.sections
                .iter()
                .map(|s| {
                    order.iter().position(|n| *n == s.until).unwrap_or_else(|| {
                        panic!("section {}: until {} is no stage", s.id, s.until)
                    })
                })
                .collect();
        assert!(ends.windows(2).all(|w| w[0] < w[1]), "{ends:?}");
        assert_eq!(pb.sections.last().unwrap().until, "hall-of-fame-2");
        let at = |st: &str| {
            pb.sections[e.section_index_for(&order, st).unwrap()]
                .id
                .as_str()
        };
        assert_eq!(at("misty"), "cerulean");
        assert_eq!(at("rival-cerulean"), "bill");
        assert_eq!(at("giovanni1"), "hideout");
        assert_eq!(at("surge"), "tower");
        assert_eq!(at("safari-walk"), "koga");
        assert_eq!(at("erika"), "giovanni3");
        assert_eq!(at("hall-of-fame"), "league1");
        assert_eq!(at("hof1-reset"), "postgame");
        assert_eq!(at("mewtwo"), "mewtwo");
        assert_eq!(at("champion-2"), "league2");
        assert_eq!(at("hall-of-fame-2"), "league2");
    }

    fn dex() -> &'static Dex {
        static D: std::sync::OnceLock<Dex> = std::sync::OnceLock::new();
        D.get_or_init(Dex::load)
    }

    fn pb(json: &str) -> Playbook {
        serde_json::from_str(json).unwrap()
    }

    const BASE: &str = r#"{
      "name": "t", "version": "LG", "starter": "SPECIES_SQUIRTLE",
      "setup": {"options": {"text": "fast", "scene": "off", "style": "set", "button_mode": "l=a", "sound": "stereo"},
                "title_press_s": 13.68, "wild_seed": 51591,
                "starter": {"natures": ["Rash"], "min_iv": [0,0,0,0,30,0], "source": "test"}},
      "params": {"brock_hp": 9, "balls": 2},
      "sections": [{
        "id": "s", "title": "S", "until": "brock", "sites": ["MAP_ROUTE3"],
        "encounters": [
          {"species": "SPECIES_SPEAROW", "act": {"catch": {"ball": "ITEM_POKE_BALL", "max_balls": {"param": "balls"},
             "weaken": "MOVE_BUBBLE", "throw_below": 0.5}}},
          {"species": "SPECIES_PIDGEY", "act": {"fight": {"rules": []}}},
          {"species": "*", "act": "run"}
        ],
        "trainers": [{"trainer": "TRAINER_LEADER_BROCK", "mons": [
          {"species": "SPECIES_ONIX", "rules": [
            {"when": {"all": [{"foe_used": "MOVE_BIND"}, {"not": "torrent"}]}, "then": {"move": "MOVE_TACKLE"}},
            {"when": {"hp_le": {"param": "brock_hp"}}, "then": {"move": "MOVE_WITHDRAW"}},
            {"then": {"move": "MOVE_WATER_GUN"}}]}]},
          {"trainer": "TRAINER_CAMPER_LIAM", "optional": true, "fight_if": {"level_le": 11}, "mons": []}],
        "resets": [{"when": {"timer_ge": 900}, "reason": "slow"}]
      }]
    }"#;

    fn obs(hp: i32, foe: &str, bar: u32) -> Obs {
        Obs {
            timer_s: 800.0,
            party: vec![MonObs {
                species: "SPECIES_SQUIRTLE".into(),
                level: 12,
                hp,
                max_hp: 33,
                status: "none".into(),
                stats: [17, 21, 17, 19, 20],
                moves: vec![
                    ("MOVE_TACKLE".into(), 30),
                    ("MOVE_WITHDRAW".into(), 40),
                    ("MOVE_WATER_GUN".into(), 25),
                    ("MOVE_BUBBLE".into(), 0),
                ],
            }],
            bag: vec![("ITEM_POKE_BALL".into(), 3)],
            battle: Some(BattleObs {
                trainer: None,
                foe_species: foe.into(),
                foe_level: 7,
                foe_status: "none".into(),
                foe_bar_px: bar,
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    fn field_rules_fall_through_a_noop() {
        let p = pb(BASE);
        let e = Engine::new(&p, dex());
        let rules: Vec<Rule> = serde_json::from_str(
            r#"[{"when": {"status": "poison"}, "then": {"poison_walk": 99}},
                {"when": {"status": "poison"}, "then": {"item": "ITEM_ANTIDOTE"}},
                {"when": {"hp_le": 14}, "then": {"item": "ITEM_POTION"}}]"#,
        )
        .unwrap();
        let mut o = obs(12, "SPECIES_ONIX", 48);
        o.party[0].status = "poison".into();
        o.bag = vec![("ITEM_ANTIDOTE".into(), 1), ("ITEM_POTION".into(), 1)];
        assert_eq!(
            e.field_action(&rules, &o),
            Some(Act::Item("ITEM_ANTIDOTE".into()))
        );
        o.party[0].status = "none".into();
        assert_eq!(
            e.field_action(&rules, &o),
            Some(Act::Item("ITEM_POTION".into()))
        );
        o.bag.clear();
        assert_eq!(e.field_action(&rules, &o), None);
    }

    #[test]
    fn first_matching_rule_wins() {
        let p = pb(BASE);
        let e = Engine::new(&p, dex());
        let sec = &p.sections[0];
        let m = BattleMem::default();
        let mut o = obs(20, "SPECIES_ONIX", 48);
        assert_eq!(
            e.trainer_action(sec, "TRAINER_LEADER_BROCK", &o, &m),
            Act::Move("MOVE_WATER_GUN".into())
        );
        o.party[0].hp = 9;
        assert_eq!(
            e.trainer_action(sec, "TRAINER_LEADER_BROCK", &o, &m),
            Act::Move("MOVE_WITHDRAW".into())
        );
        // Bind seen last turn and out of Torrent (20 > 33 / 3): stall with Tackle.
        o.party[0].hp = 20;
        o.battle.as_mut().unwrap().last = Some(TurnObs {
            foe_move: Some("MOVE_BIND".into()),
            ..Default::default()
        });
        assert_eq!(
            e.trainer_action(sec, "TRAINER_LEADER_BROCK", &o, &m),
            Act::Move("MOVE_TACKLE".into())
        );
    }

    #[test]
    fn catch_weakens_then_throws_then_runs_and_skips_owned() {
        let p = pb(BASE);
        let e = Engine::new(&p, dex());
        let sec = &p.sections[0];
        let mut o = obs(20, "SPECIES_SPEAROW", 48);
        let d = e.encounter(sec, &o);
        assert!(matches!(d, EncDecision::Catch(_)));
        let mut m = BattleMem {
            last_move: Some("MOVE_WATER_GUN".into()),
            ..Default::default()
        };
        // Bubble has no PP: the fallback repeats the last move.
        assert_eq!(
            e.wild_action(&d, &o, &m),
            Act::Move("MOVE_WATER_GUN".into())
        );
        o.battle.as_mut().unwrap().foe_bar_px = 22; // 0.46 -> eyeballed 0.5
        assert_eq!(
            e.wild_action(&d, &o, &m),
            Act::Ball("ITEM_POKE_BALL".into())
        );
        m.note(&Act::Ball("ITEM_POKE_BALL".into()));
        m.note(&Act::Ball("ITEM_POKE_BALL".into()));
        assert_eq!(e.wild_action(&d, &o, &m), Act::Run);
        o.owned.push("SPECIES_SPEAROW".into());
        assert_eq!(e.encounter(sec, &o), EncDecision::Run);
        let o2 = obs(20, "SPECIES_PIDGEY", 48);
        assert_eq!(e.encounter(sec, &o2), EncDecision::Fight(vec![]));
        // No rule: the strongest damaging move with PP.
        assert_eq!(
            e.wild_action(&EncDecision::Fight(vec![]), &o2, &BattleMem::default()),
            Act::Move("MOVE_WATER_GUN".into())
        );
    }

    #[test]
    fn optional_trainers_and_resets() {
        let p = pb(BASE);
        let e = Engine::new(&p, dex());
        let sec = &p.sections[0];
        let mut o = obs(20, "SPECIES_ONIX", 48);
        o.battle = None;
        assert!(!e.fight_trainer(sec, "TRAINER_CAMPER_LIAM", &o));
        o.party[0].level = 11;
        assert!(e.fight_trainer(sec, "TRAINER_CAMPER_LIAM", &o));
        assert!(e.fight_trainer(sec, "TRAINER_UNLISTED", &o));
        assert_eq!(e.reset(sec, &o), None);
        o.timer_s = 901.0;
        assert_eq!(e.reset(sec, &o), Some("slow".into()));
    }

    /// A catch's own rules come first (a Potion at low HP); a lost lab rival is a reset condition.
    #[test]
    fn catch_rules_and_lost_rival() {
        let mut p = pb(BASE);
        if let EncAct::Catch(c) = &mut p.sections[0].encounters[0].act {
            c.rules = vec![Rule {
                when: Cond::HpFracLe(Num::Lit(0.4)),
                then: Act::Item("ITEM_POTION".into()),
                note: String::new(),
            }];
        }
        p.sections[0].resets.push(super::super::schema::ResetRule {
            when: Cond::Lost("TRAINER_RIVAL_OAKS_LAB_BULBASAUR".into()),
            reason: "lost".into(),
        });
        let e = Engine::new(&p, dex());
        let sec = &p.sections[0];
        let mut o = obs(10, "SPEAROW", 22);
        o.battle.as_mut().unwrap().foe_species = "SPECIES_SPEAROW".into();
        o.bag.push(("ITEM_POTION".into(), 1));
        let d = e.encounter(sec, &o);
        let m = BattleMem::default();
        assert_eq!(e.wild_action(&d, &o, &m), Act::Item("ITEM_POTION".into()));
        o.party[0].hp = 30;
        assert_eq!(
            e.wild_action(&d, &o, &m),
            Act::Ball("ITEM_POKE_BALL".into())
        );
        o.battle = None;
        assert_eq!(e.reset(sec, &o), None);
        o.lost.push("TRAINER_RIVAL_OAKS_LAB_BULBASAUR".into());
        assert_eq!(e.reset(sec, &o), Some("lost".into()));
    }

    /// Rules may read the last turn's battle text: who moved first, crits, misses, effectiveness.
    #[test]
    fn battle_text_conditions() {
        let p = pb(BASE);
        let e = Engine::new(&p, dex());
        let mut o = obs(20, "SPECIES_ONIX", 48);
        let c = |s: &str| -> Cond { serde_json::from_str(s).unwrap() };
        // No last turn yet (the first menu): every battle-text condition is false.
        for s in [
            r#""moved_first""#,
            r#""crit_taken""#,
            r#""crit_dealt""#,
            r#""missed""#,
            r#""foe_missed""#,
            r#""super_effective""#,
            r#""not_very_effective""#,
            r#""foe_super_effective""#,
            r#""foe_not_very_effective""#,
        ] {
            assert!(!e.cond(&c(s), &o), "{s}");
        }
        o.battle.as_mut().unwrap().last = Some(TurnObs {
            moved_first: true,
            crit_taken: true,
            foe_missed: false,
            super_effective: true,
            foe_not_very_effective: true,
            ..Default::default()
        });
        assert!(e.cond(&c(r#""moved_first""#), &o));
        assert!(e.cond(&c(r#""crit_taken""#), &o));
        assert!(!e.cond(&c(r#""crit_dealt""#), &o));
        assert!(!e.cond(&c(r#""foe_missed""#), &o));
        assert!(e.cond(&c(r#""super_effective""#), &o));
        assert!(!e.cond(&c(r#""not_very_effective""#), &o));
        assert!(e.cond(&c(r#""foe_not_very_effective""#), &o));
        assert!(e.cond(
            &c(r#"{"all": ["moved_first", {"not": "missed"}, "crit_taken"]}"#),
            &o
        ));
    }

    #[test]
    fn section_lookup_by_stage_order() {
        let p = pb(BASE);
        let e = Engine::new(&p, dex());
        let order = ["power-on", "starter", "brock", "misty"];
        assert_eq!(e.section_index_for(&order, "starter"), Some(0));
        assert_eq!(e.section_index_for(&order, "brock"), Some(0));
        assert_eq!(e.section_index_for(&order, "misty"), None);
    }
}
