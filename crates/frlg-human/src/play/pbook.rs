//! The playbook executor in tier 1 (`human-run/playbook/DESIGN.md`, phase 3): the controller's walker,
//! menus and battle input, with every decision the playbook makes taken from the playbook engine
//! (`crate::playbook::Engine`) on an [`Obs`] built from RAM. Only this module and the playbook branch of
//! `play/battle.rs` read RAM for the engine; they build the human view and nothing more.
//!
//! Hooks (each a no-op without `--playbook`):
//! - wild encounters: [`encounter`] (catch / fight / run) from `dex::wild_battle`;
//! - battle turns: `battle::fight` with [`PbBattle`] (moves, items, balls, run);
//! - pre-fight field rules: [`pre_fight`] from `early::preheal` and before Misty;
//! - stage ends: [`stage_done`] (hunts, section-end field rules, reset rules, the section index);
//! - the title exit: the wild seed of the setup is written (assumption 1 of DESIGN.md).
use serde_json::json;

use crate::data::Dex;
use crate::playbook::obs::{MonObs, Obs, StarterObs};
use crate::playbook::schema::{Act, Rule, Section};
use crate::playbook::{EncDecision, Engine, Playbook};

use super::battle_ram::BattleRam;
use super::names::names;
use super::ram::Ram;
use super::session::{PResult, PlayError, Session};

/// The playbook a played attempt follows, and where in it the attempt is.
pub struct PbRun {
    pub pb: &'static Playbook,
    pub dex: &'static Dex,
    /// Index of the current section.
    pub sec: usize,
    /// Trainers lost to without a blackout (the lab rival, `decompiled/src/battle_setup.c:905-915`): the
    /// human saw the loss, so the reset rules may read it (`Cond::Lost`). Not kept across a resume.
    pub lost: Vec<String>,
}

impl PbRun {
    pub fn new(pb: Playbook, dex: &'static Dex) -> Self {
        PbRun {
            pb: Box::leak(Box::new(pb)),
            dex,
            sec: 0,
            lost: vec![],
        }
    }

    pub fn engine(&self) -> Engine<'static> {
        Engine::new(self.pb, self.dex)
    }

    pub fn section(&self) -> Option<&'static Section> {
        self.pb.sections.get(self.sec)
    }
}

/// What a battle needs from the playbook (`play::battle::BattleCfg::pb`).
#[derive(Clone)]
pub struct PbBattle {
    pub pb: &'static Playbook,
    pub dex: &'static Dex,
    pub section: &'static Section,
    /// The encounter decision of a wild battle (`None` for a trainer battle).
    pub enc: Option<EncDecision>,
    /// The field view at the battle's start (starter, owned species, money); the battle fills in the
    /// party, the bag, the timer and the battle itself.
    pub base: Obs,
}

impl PbBattle {
    pub fn engine(&self) -> Engine<'static> {
        Engine::new(self.pb, self.dex)
    }
}

/// `STATUS1_*` bits (`decompiled/include/constants/battle.h`) as the rules' status names.
pub fn status_name(bits: u32) -> &'static str {
    if bits & 0x7 != 0 {
        "sleep"
    } else if bits & ((1 << 3) | (1 << 7)) != 0 {
        "poison"
    } else if bits & (1 << 4) != 0 {
        "burn"
    } else if bits & (1 << 5) != 0 {
        "freeze"
    } else if bits & (1 << 6) != 0 {
        "paralysis"
    } else {
        "none"
    }
}

/// The starter as the reset showed it: nature (personality % 25, `GetNature`,
/// `decompiled/src/pokemon.c:5020-5023`) and IVs of party slot 0.
fn starter_obs(s: &mut Session) -> StarterObs {
    let Ok(ram) = BattleRam::new(s.obs.symbols()) else {
        return StarterObs::default();
    };
    match ram.player_party(s.hf.rec.emu()).first() {
        Some(m) => StarterObs {
            nature: frlg_mon::stats::NATURE_NAMES[(m.personality % 25) as usize].to_string(),
            ivs: m.ivs,
        },
        None => StarterObs::default(),
    }
}

/// The field view now: party (summary screens), bag, money, Pokédex, timer, starter.
pub fn field_obs(s: &mut Session) -> Obs {
    let n = names();
    let party: Vec<MonObs> = Ram::new(&s.obs)
        .party(s.hf.rec.emu())
        .iter()
        .map(|m| MonObs {
            species: n.species(m.species).to_string(),
            level: m.level as u32,
            hp: m.hp as i32,
            max_hp: m.max_hp as i32,
            status: status_name(m.status).into(),
            stats: m.stats.map(|v| v as i32),
            moves: m
                .moves
                .iter()
                .zip(m.pp)
                .filter(|(&mv, _)| mv != 0)
                .map(|(&mv, pp)| (n.mv(mv).to_string(), pp as u32))
                .collect(),
        })
        .collect();
    let mut bag = vec![];
    for p in 0..super::ram::POCKETS.len() {
        for (it, c) in Ram::new(&s.obs).pocket(s.hf.rec.emu(), p) {
            bag.push((n.item(it).to_string(), c as u32));
        }
    }
    let own = super::dex::owned_set(s);
    let owned = s
        .plan
        .dex
        .species
        .iter()
        .filter(|sp| sp.dex > 0 && own.get(sp.dex as usize).copied().unwrap_or(false))
        .map(|sp| sp.name.clone())
        .collect();
    let money = Ram::new(&s.obs).money(s.hf.rec.emu());
    let starter = starter_obs(s);
    Obs {
        timer_s: s.timer().unwrap_or(0.0),
        tid: None,
        starter,
        party,
        bag,
        money,
        owned,
        lost: s.pb.as_ref().map(|r| r.lost.clone()).unwrap_or_default(),
        battle: None,
    }
}

/// The battle's starting state for the fidelity check (`playbook::fidelity`, `frlg-human pbfid`): the
/// lead's full record (exp, IVs, EVs, nature, stats, moves with PP, status), the bag, badges and the
/// timer. Not an input to any decision: the simulator replays the same fight from it.
fn start_dump(s: &mut Session, base: &Obs) {
    let Ok(ram) = BattleRam::new(s.obs.symbols()) else {
        return;
    };
    let emu = s.hf.rec.emu();
    let Some(m) = ram.player_party(emu).into_iter().next() else {
        return;
    };
    let exp = Ram::new(&s.obs)
        .party(s.hf.rec.emu())
        .first()
        .map_or(0, |p| p.exp);
    let badges = super::battle_ram::badges(&s.obs, s.hf.rec.emu());
    let n = names();
    let st = json!({
        "species": n.species(m.species),
        "level": m.level,
        "exp": exp,
        "hp": m.hp,
        "max_hp": m.max_hp,
        "status": m.status,
        "nature": (m.personality % 25),
        "ivs": m.ivs,
        "evs": m.evs,
        "stats": m.stats,
        "moves": m.moves.iter().zip(m.pp).filter(|(&mv, _)| mv != 0)
            .map(|(&mv, pp)| (n.mv(mv).to_string(), pp)).collect::<Vec<_>>(),
        "held": n.item(m.item),
        "bag": base.bag,
        "owned": base.owned,
        "badges": badges,
        "timer": base.timer_s,
    });
    // The state goes into the text as well: a dead attempt's `events.jsonl` is cut back to its last
    // checkpoint, and only the stderr log keeps the fight that killed it.
    s.event("pbstart", format!("battle start state {st}"), st);
}

/// The playbook side of a battle about to be played in the current section.
pub fn battle_cfg(s: &mut Session, enc: Option<EncDecision>) -> Option<PbBattle> {
    let (pb, dex, section) = {
        let r = s.pb.as_ref()?;
        (r.pb, r.dex, r.section()?)
    };
    let base = field_obs(s);
    start_dump(s, &base);
    Some(PbBattle {
        pb,
        dex,
        section,
        enc,
        base,
    })
}

/// A wild battle is on screen: the playbook's decision for it (`None` without a playbook).
pub fn encounter(s: &mut Session) -> Option<EncDecision> {
    let r = s.pb.as_ref()?;
    let (e, sec) = (r.engine(), r.section()?);
    let mut o = field_obs(s);
    // The wild mon from `gEnemyParty` (`gBattleMons` still holds the last battle's mons when the battle
    // starts: the 2026-11-27 p2-s1 run read the rival's Bulbasaur for a Route 1 encounter).
    let (species, level) = super::dex::wild_mon(s);
    struct Foe {
        species: u16,
        level: u8,
    }
    let foe = Foe { species, level };
    let n = names();
    o.battle = Some(crate::playbook::obs::BattleObs {
        foe_species: n.species(foe.species).to_string(),
        foe_level: foe.level as u32,
        foe_status: "none".into(),
        foe_bar_px: crate::playbook::obs::BAR_PX,
        ..Default::default()
    });
    let Some(d) = e.encounter_rule(sec, &o) else {
        if sec.controller_fallback {
            s.event(
                "playbook",
                format!(
                    "wild {} Lv{} in section {}: no rule: the old controller decides",
                    n.species(foe.species).trim_start_matches("SPECIES_"),
                    foe.level,
                    sec.id
                ),
                json!({"section": sec.id, "species": n.species(foe.species), "level": foe.level, "fallback": "controller"}),
            );
            return None;
        }
        return Some(log_encounter(
            s,
            sec,
            foe.species,
            foe.level,
            EncDecision::Run,
        ));
    };
    Some(log_encounter(s, sec, foe.species, foe.level, d))
}

fn log_encounter(
    s: &mut Session,
    sec: &Section,
    species: u16,
    level: u8,
    d: EncDecision,
) -> EncDecision {
    let n = names();
    struct Foe {
        species: u16,
        level: u8,
    }
    let foe = Foe { species, level };
    s.event(
        "playbook",
        format!(
            "wild {} Lv{} in section {}: {}",
            // The species stays an identifier: `playbook::fidelity::played_fights` parses it.
            n.species(foe.species).trim_start_matches("SPECIES_"),
            foe.level,
            sec.id,
            match &d {
                EncDecision::Run => "run".to_string(),
                EncDecision::Fight(_) => "fight".to_string(),
                EncDecision::Catch(c) => format!(
                    "catch with {}s",
                    crate::playbook::render::game_name(&c.ball)
                ),
            }
        ),
        json!({"section": sec.id, "species": n.species(foe.species), "level": foe.level}),
    );
    d
}

/// Apply field rules until none matches (at most 8 actions): items on the lead, the poison walk.
pub fn apply_field(s: &mut Session, rules: &[Rule], what: &str) -> PResult<()> {
    let Some(e) = s.pb.as_ref().map(|r| r.engine()) else {
        return Ok(());
    };
    for _ in 0..8 {
        let o = field_obs(s);
        let Some(a) = e.field_action(rules, &o) else {
            return Ok(());
        };
        let (hp, max) = o.me().map_or((0, 0), |m| (m.hp, m.max_hp));
        s.event(
            "playbook",
            format!(
                "{what}: {} (lead {hp}/{max} HP, {})",
                crate::playbook::render::act_label(&e, &a),
                o.me().map_or("", |m| m.status.as_str())
            ),
            json!({"what": what, "action": format!("{a:?}"), "hp": hp, "max_hp": max}),
        );
        match a {
            Act::Item(i) => {
                super::shop::use_item_on(s, &i, 0)?;
            }
            Act::PoisonWalk(n) => {
                let target = e.num(&n) as i32;
                super::early::poison_walk(s, target)?;
            }
            Act::Reset(r) => return Err(PlayError::Reset(r)),
            other => {
                s.event(
                    "model-vs-actual",
                    format!("{what}: field action {other:?} has no field meaning: ignored"),
                    json!({}),
                );
                return Ok(());
            }
        }
    }
    Ok(())
}

/// Before a trainer fight: the trainer plan's `pre` rules (no plan: nothing).
pub fn pre_fight(s: &mut Session, trainer: &str) -> PResult<()> {
    let Some(sec) = s.pb.as_ref().and_then(|r| r.section()) else {
        return Ok(());
    };
    let Some(t) = sec.trainers.iter().find(|t| t.trainer == trainer) else {
        return Ok(());
    };
    apply_field(
        s,
        &t.pre,
        &format!("before {}", trainer.trim_start_matches("TRAINER_")),
    )
}

/// After a stage's checkpoint: the hunts that run after it, then, if the stage ends the section, the
/// section's field rules and reset rules, and the move to the next section.
pub fn stage_done(s: &mut Session, stage: &str) -> PResult<()> {
    let Some((pb, sec_i)) = s.pb.as_ref().map(|r| (r.pb, r.sec)) else {
        return Ok(());
    };
    let Some(sec) = pb.sections.get(sec_i) else {
        return Ok(());
    };
    let e = s.pb.as_ref().unwrap().engine();
    run_hunts(s, stage)?;
    if sec.until != stage {
        return Ok(());
    }
    apply_field(s, &sec.field, &format!("end of {}", sec.id))?;
    let o = field_obs(s);
    if let Some(reason) = e.reset(sec, &o) {
        s.event(
            "playbook",
            format!(
                "reset at the end of {} ({:.0} s): {reason}",
                sec.id, o.timer_s
            ),
            json!({"section": sec.id, "timer": o.timer_s, "reason": reason}),
        );
        return Err(PlayError::Reset(reason));
    }
    s.event(
        "playbook",
        format!("section {} done at {:.1} s", sec.id, o.timer_s),
        json!({"section": sec.id, "timer": o.timer_s,
               "lead_hp": o.me().map(|m| m.hp), "lead_level": o.me().map(|m| m.level),
               "owned": o.owned.len()}),
    );
    if let Some(r) = s.pb.as_mut() {
        r.sec += 1;
    }
    Ok(())
}

/// The hunts of the current section that run after `key`: a stage (from [`stage_done`]) or a trainer the stage
/// has just fought (`early::route3`: Main97's Route 3 Spearow right after James,
/// `human-run/video-analysis/main97-spearow.md`).
pub fn run_hunts(s: &mut Session, key: &str) -> PResult<()> {
    let Some((pb, sec_i)) = s.pb.as_ref().map(|r| (r.pb, r.sec)) else {
        return Ok(());
    };
    let Some(sec) = pb.sections.get(sec_i) else {
        return Ok(());
    };
    let e = s.pb.as_ref().unwrap().engine();
    let stage = key;
    for h in sec.hunts.iter().filter(|h| h.after == stage) {
        if e.num(&h.max_s) <= 0.0 {
            continue;
        }
        let o = field_obs(s);
        if !h.full && h.species.iter().all(|sp| o.owns(sp)) {
            s.event(
                "playbook",
                format!("hunt at {}: not needed", h.site),
                json!({"site": h.site}),
            );
            continue;
        }
        apply_field(s, &h.pre, &format!("before the {} hunt", h.site))?;
        let o = field_obs(s);
        if !e.cond(&h.when, &o) {
            s.event(
                "playbook",
                format!("hunt at {}: not needed", h.site),
                json!({"site": h.site}),
            );
            continue;
        }
        // The controller's hunt walks the grass; the engine decides every encounter in it. Steps from
        // the time budget at run speed (8 frames a tile, `event_object_movement.c`).
        let steps = (e.num(&h.max_s) * super::FPS / 8.0) as u32;
        // A grind (`full`) wants every species, so the hunt never counts the site as done and walks its
        // whole budget; the engine still decides every encounter.
        let skip: Vec<String> = if h.full {
            vec![]
        } else {
            s.plan
                .dex
                .species
                .iter()
                .filter(|sp| !h.species.contains(&sp.name))
                .map(|sp| sp.name.clone())
                .collect()
        };
        let hunt = crate::params::Hunt {
            after: stage.into(),
            site: h.site.clone(),
            area: "land".into(),
            steps,
            skip,
            detour_tiles: 0,
            on_route: true,
            stop_after: if h.full { 0 } else { 1 },
            repel_level: 0,
        };
        s.event(
            "playbook",
            format!(
                "hunt at {} for {:?}: up to {steps} steps",
                h.site, h.species
            ),
            json!({"site": h.site, "steps": steps}),
        );
        let rep = super::dex::hunt(s, &hunt)?;
        s.event(
            "playbook",
            format!("hunt at {} done: {:?}", h.site, rep.why),
            json!({"site": h.site}),
        );
    }
    Ok(())
}
