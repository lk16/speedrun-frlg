//! The fast simulator executor (`human-run/playbook/DESIGN.md`, phase 4): the same engine as the
//! controller, on an [`Obs`] built from the simulator's state, over the controller's route skeleton.
//!
//! - Battles: `battle::fight_policy` (the decomp's damage pipeline and trainer AI); every player action
//!   comes from the engine. The policy closure sees the foe's exact HP only to draw the bar
//!   (`obs::bar_px`); the engine reads the eyeballed fraction.
//! - Time: per stage a measured base (walking, text, fixed trainer intros and outros: `calib.json`, from
//!   played tier-1 runs of the controller), plus per battle turn, per wild battle, per throw / catch /
//!   flee constants measured the same way.
//! - Encounters: per stage the encounter-tile checks of the controller's walk at the map's rate
//!   (`rate * 16 / 1600` per check, `decompiled/src/wild_encounter.c:309-332`; the 5 % cooldown gate,
//!   `:707-755`), or a fixed count where the setup's seed fixes it (seed 51591: one encounter on the third
//!   Route 1 crossing, none to Sammy). Slots by `encounter_rates` (`wild_encounters.json`).
//! - Off the timer: the starter-manip model (`manip.rs` `draw`, the plan's press probability), with the
//!   playbook's starter target.
use serde::{Deserialize, Serialize};

use crate::battle::{self, Action, Mon, Status1, Tactics};
use crate::data::{Area, Dex};
use crate::rng::{GameRng, Rng};

use super::engine::{BattleMem, EncDecision, Engine};
use super::obs::{bar_px, status_name, BattleObs, MonObs, Obs, StarterObs, TurnObs};
use super::schema::{Act, Hunt, Playbook, Rule, Section};

const FPS: f64 = 59.7275;

/// Encounter checks of one stage on one map.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct EncCal {
    pub site: String,
    /// Encounter-tile checks (steps on grass) of the controller's walk.
    #[serde(default)]
    pub checks: u32,
    /// The seed fixes the count here (overrides `checks`).
    #[serde(default)]
    pub fixed: Option<u32>,
    /// These checks come after the stage's trainers (the forest's north half, after Sammy).
    #[serde(default)]
    pub after: bool,
}

/// One controller stage, as measured.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StageCal {
    pub stage: String,
    /// Seconds of the stage not spent in battle turns (walking, text, trainer intros and outros).
    pub base_s: f64,
    #[serde(default)]
    pub enc: Vec<EncCal>,
    /// Trainers fought in the stage, in order.
    #[serde(default)]
    pub trainers: Vec<String>,
    /// Items the stage adds (pickups, Oak's balls, marts): (item, count), or a top-up with `to`.
    #[serde(default)]
    pub give: Vec<Give>,
    /// A Pokémon Center heal at the stage end.
    #[serde(default)]
    pub heal: bool,
    /// A move taught (the Mega Kick tutor).
    #[serde(default)]
    pub teach: Option<String>,
    /// Rare Candies eaten by the lead at the stage end, after its heal: the controller picks up the Mt. Moon
    /// 1F ball (42, 35) (`FLAG_HIDE_MT_MOON_1F_RARE_CANDY`, `decompiled/data/maps/MtMoon_1F/map.json:170`)
    /// and eats it after the Cerulean Center (`play/early2.rs`, the plan's `elixirs` candy after
    /// `cerulean-heal`). Each sets the exp to the next level's (`ITEM3_LEVEL_UP`,
    /// `decompiled/src/pokemon.c:4164-4171`) and offers that level's moves.
    #[serde(default)]
    pub candy: u32,
    /// A further Rare Candy eaten with `candy` when the playbook param of this name is positive, at this
    /// many seconds of detour and pickup: the hidden one at Cerulean (18, 7)
    /// (`FLAG_HIDDEN_ITEM_CERULEAN_CITY_RARE_CANDY`, `decompiled/data/maps/CeruleanCity/map.json:389-395`).
    #[serde(default)]
    pub hidden_candy: Option<(String, f64)>,
    /// The lead holds this berry from here (the Persim Berry).
    #[serde(default)]
    pub hold: Option<String>,
    /// A Center heal at the stage end when the playbook's route choice of this name is taken.
    #[serde(default)]
    pub branch_heal: Option<(String, f64)>,
    /// Seconds a playbook switch adds: `(param, seconds when it is on (> 0), seconds when it is off)`
    /// (the Cerulean mart, `cerulean_mart`: its visit at Cerulean, or two more rows at the Pewter mart). A
    /// playbook without the param counts as on, as in the controller (`early2::pb_cerulean_mart`).
    #[serde(default)]
    pub param_s: Vec<(String, f64, f64)>,
    /// Seconds per action menu in this stage's trainer fights, when they differ from `Calib::turn_s`
    /// (the lab: the Oak tutorial controller's short turns, about 5.7 s a menu played).
    #[serde(default)]
    pub turn_s: Option<f64>,
    /// The wild LCG's index (advances from the setup's seed) at the stage end, one per played run: the
    /// simulator draws one. The tier-1 runs read `sWildEncounterData.rngState` at the checkpoint
    /// (`frlg-human play-inspect`); stages before it are walked with the seed's fixed counts.
    #[serde(default)]
    pub wild_idx: Vec<u32>,
    /// Rate tests the stage's walk makes (the LCG advances once per test, `wild_encounter.c:302-307`),
    /// one per played run: the simulator draws one and adds it at the stage end (Mt. Moon under Repel:
    /// every test, no battle).
    #[serde(default)]
    pub wild_rolls: Vec<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Give {
    pub item: String,
    #[serde(default)]
    pub n: u32,
    /// Top up to this count instead of adding `n`.
    #[serde(default)]
    pub to: Option<u32>,
    /// Only when this playbook param is off (0): a purchase moved here from a later mart.
    #[serde(default)]
    pub if_off: Option<String>,
    /// Only when this playbook param is on (> 0): an optional pickup or purchase.
    #[serde(default)]
    pub if_on: Option<String>,
    /// Count from this playbook param instead of `n` / `to` (with `to_param`: a top-up target).
    #[serde(default)]
    pub n_param: Option<String>,
    #[serde(default)]
    pub to_param: Option<String>,
    /// Given after the stage's trainers instead of before them: a pickup the controller makes after a
    /// fight (the forest's hidden Potion at (3, 22), taken after Sammy, `play/early.rs` `forest`).
    #[serde(default)]
    pub after: bool,
}

/// `human-run/playbook/calib.json`.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Calib {
    pub source: Vec<String>,
    pub stages: Vec<StageCal>,
    /// Seconds per player action menu in a battle (text, animations off, the turn itself).
    pub turn_s: f64,
    /// A wild battle's fixed cost: the intro to the first menu and the outro.
    pub wild_s: f64,
    /// One ball thrown, and the extra text of a catch (Pokédex page, nickname prompt).
    pub throw_s: f64,
    pub catch_end_s: f64,
    /// Seconds per HP of a poisoned walk (1 HP per 4 steps, `field_poison.c`).
    pub poison_s_per_hp: f64,
    /// Spread of the base seconds of a stage (human variance), as a fraction.
    #[serde(default)]
    pub base_cv: f64,
    /// Extra seconds of an optional trainer when it is fought (walk, intro, outro).
    #[serde(default)]
    pub optional_s: std::collections::BTreeMap<String, f64>,
    /// A wild battle run from on its first menu, start to field (replaces `wild_s` + `turn_s` there).
    #[serde(default)]
    pub run_battle_s: Option<f64>,
    /// Seconds an action menu of a wild battle (weakening, fighting) costs; `turn_s` when absent.
    #[serde(default)]
    pub wild_turn_s: Option<f64>,
    /// Seconds of walking to a hunt's grass and back, keyed `after:site` (charged when the hunt runs).
    #[serde(default)]
    pub hunt_detour_s: std::collections::BTreeMap<String, f64>,
    /// Seconds per encounter check while pacing in a hunt's grass (a turn or a step; battles apart).
    /// 8 frames when absent.
    #[serde(default)]
    pub hunt_check_s: Option<f64>,
}

pub const CALIB_JSON: &str = "human-run/playbook/calib.json";

/// How an attempt ended.
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    /// Reached the end of the playbook (Misty beaten).
    Done,
    Death(String),
    Reset(String),
}

#[derive(Clone, Debug)]
pub struct AttemptRes {
    pub end: End,
    /// Run timer at the end (seconds since New Game).
    pub timer_s: f64,
    /// Wall seconds of the attempt: off-timer starter phase plus the timer.
    pub wall_s: f64,
    pub off_s: f64,
    /// Section ends reached: (section id, timer).
    pub splits: Vec<(String, f64)>,
    pub level: u32,
    pub owned: Vec<String>,
    pub wild: u32,
    pub turns: u32,
    /// Trainers lost to without a blackout (the lab rival).
    pub lost: Vec<String>,
    /// Timer seconds spent in hunts (walking and the battles in the grass).
    pub hunt_s: f64,
    /// Encounter checks made in hunts.
    pub hunt_checks: u32,
    /// The carry's state at the start of every trainer fight (`pbsim --fights`, the exp audit).
    pub fights: Vec<FightLog>,
}

/// The carry at the start of one trainer fight, and how the fight went.
#[derive(Clone, Debug)]
pub struct FightLog {
    pub trainer: String,
    pub level: u32,
    pub exp: u32,
    pub hp: i32,
    pub max_hp: i32,
    pub potions: u32,
    /// The carry knows Water Gun.
    pub water_gun: bool,
    pub won: bool,
    pub turns: u32,
}

/// Exp, level-up stats and level-up moves of the carry, mid-fight or not.
#[derive(Clone)]
struct Grow {
    exp: u32,
    ivs: [u32; 6],
    evs: [u32; 6],
    nature: u8,
    badges: u8,
}

/// Exp and EVs for one knocked-out foe; each level-up recomputes the stats at the same species (an
/// evolution waits for the battle's end, [`St::restat`]) and offers the level's moves (the controller's
/// `replace_slot` rule when four are known).
#[allow(clippy::too_many_arguments)]
fn grow(
    dex: &Dex,
    ctx: &crate::sim::Ctx,
    g: &mut Grow,
    m: &mut Mon,
    species: usize,
    level: u32,
    trainer: bool,
) {
    let sp = &dex.species[species];
    g.exp += frlg_mon::stats::exp_gain(sp.exp_yield as u8, level as u8, trainer);
    for (e, y) in g.evs.iter_mut().zip(sp.ev_yield) {
        *e = (*e + y).min(255);
    }
    let new = frlg_mon::stats::level_from_exp(frlg_mon::stats::Growth::MediumSlow, g.exp) as u32;
    while m.level < new {
        m.level += 1;
        let n = battle::make_mon(dex, m.species, m.level, g.ivs, g.evs, g.nature, g.badges);
        m.hp = (m.hp + n.max_hp - m.max_hp).clamp(0, n.max_hp);
        m.max_hp = n.max_hp;
        m.stat = n.stat;
        let l = m.level;
        let learn: Vec<usize> = dex.species[m.species]
            .learnset
            .iter()
            .filter(|(lv, _)| *lv == l)
            .map(|x| x.1)
            .collect();
        for mv in learn {
            learn_move(dex, ctx, m, mv, false);
        }
    }
}

fn learn_move(dex: &Dex, ctx: &crate::sim::Ctx, m: &mut Mon, mv: usize, forced: bool) {
    if m.moves.contains(&mv) {
        return;
    }
    if m.moves.len() < 4 {
        m.moves.push(mv);
        m.pp.push(dex.moves[mv].pp as i32);
        return;
    }
    if let Some(i) = crate::sim::replace_slot(ctx, m.species, &m.moves, mv, forced) {
        m.moves[i] = mv;
        m.pp[i] = dex.moves[mv].pp as i32;
    }
}

struct Carry {
    mon: Mon,
    exp: u32,
    ivs: [u32; 6],
    evs: [u32; 6],
    nature: u8,
}

struct St<'a> {
    dex: &'a Dex,
    e: Engine<'a>,
    ctx: &'a crate::sim::Ctx<'a>,
    rng: Rng,
    game: GameRng,
    c: Carry,
    bag: Vec<(String, u32)>,
    owned: Vec<String>,
    /// Trainers lost to without a blackout (the lab rival).
    lost: Vec<String>,
    clock: f64,
    badges: u8,
    starter: StarterObs,
    wild: u32,
    turns: u32,
    hunt_s: f64,
    /// Encounter checks made in hunts.
    hunt_checks: u32,
    /// The wild-encounter LCG (`sWildEncounterData.rngState`, `decompiled/src/wild_encounter.c:661-671`):
    /// the setup's seed advanced `wild_idx` times.
    wild_seed: u32,
    wild_idx: u32,
    wild_state: u32,
    trace: bool,
    fights: Vec<FightLog>,
}

impl St<'_> {
    /// One rate test's draw: advance the wild LCG (`ISO_RANDOMIZE2`, `decompiled/include/random.h:20`) and
    /// return its upper half (`WildEncounterRandom`, `decompiled/src/wild_encounter.c:667-671`).
    fn wild_roll(&mut self) -> u32 {
        self.wild_state = self
            .wild_state
            .wrapping_mul(1_103_515_245)
            .wrapping_add(12_345);
        self.wild_idx += 1;
        self.wild_state >> 16
    }

    /// Put the wild LCG at index `i` from the setup's seed.
    fn set_wild_idx(&mut self, i: u32) {
        self.wild_state = self.wild_seed;
        self.wild_idx = 0;
        for _ in 0..i {
            self.wild_roll();
        }
    }

    fn have(&self, item: &str) -> u32 {
        self.bag.iter().find(|(n, _)| n == item).map_or(0, |b| b.1)
    }

    fn add(&mut self, item: &str, n: i64) {
        match self.bag.iter_mut().find(|(x, _)| x == item) {
            Some(b) => b.1 = (b.1 as i64 + n).max(0) as u32,
            None if n > 0 => self.bag.push((item.to_string(), n as u32)),
            None => {}
        }
    }

    fn me_obs(&self, m: &Mon) -> MonObs {
        MonObs {
            species: self.dex.species[m.species].name.clone(),
            level: m.level,
            hp: m.hp,
            max_hp: m.max_hp,
            status: status_name(m.status).into(),
            stats: m.stat,
            moves: m
                .moves
                .iter()
                .enumerate()
                .map(|(i, &mv)| {
                    // A disabled move is unusable on screen: shown as no PP.
                    let off = m.disabled.is_some_and(|(d, t)| d == mv && t > 0);
                    (
                        self.dex.moves[mv].name.clone(),
                        if off {
                            0
                        } else {
                            m.pp.get(i).copied().unwrap_or(0).max(0) as u32
                        },
                    )
                })
                .collect(),
        }
    }

    fn field_obs(&self) -> Obs {
        Obs {
            timer_s: self.clock,
            tid: None,
            starter: self.starter.clone(),
            party: vec![self.me_obs(&self.c.mon)],
            bag: self.bag.clone(),
            money: 0,
            owned: self.owned.clone(),
            lost: self.lost.clone(),
            battle: None,
        }
    }

    /// Recompute the carry's stats at its level (`CalculateMonStats`), keeping the HP lost, its moves,
    /// PP and status; level evolutions (Squirtle at 16).
    fn restat(&mut self) {
        let sp = super::facts::species_at(self.dex, self.c.mon.species, self.c.mon.level);
        let old = &self.c.mon;
        let mut m = battle::make_mon(
            self.dex,
            sp,
            old.level,
            self.c.ivs,
            self.c.evs,
            self.c.nature,
            self.badges,
        );
        m.hp = (old.hp + m.max_hp - old.max_hp).clamp(0, m.max_hp);
        m.moves = old.moves.clone();
        m.pp = old.pp.clone();
        m.status = old.status;
        m.persim = old.persim;
        if sp != old.species && !self.owned.contains(&self.dex.species[sp].name) {
            self.owned.push(self.dex.species[sp].name.clone());
        }
        self.c.mon = m;
    }

    /// Exp and EVs for a knocked-out foe; level-ups learn moves (the controller's `replace_slot` rule
    /// when four are known).
    fn grow_state(&self) -> Grow {
        Grow {
            exp: self.c.exp,
            ivs: self.c.ivs,
            evs: self.c.evs,
            nature: self.c.nature,
            badges: self.badges,
        }
    }

    fn learn(&mut self, mv: usize, forced: bool) {
        learn_move(self.dex, self.ctx, &mut self.c.mon, mv, forced);
    }

    /// A Rare Candy on the lead ([`StageCal::candy`]): exp to the next level's, stats recomputed
    /// (`CalculateMonStats` keeps the HP lost), the new level's moves offered.
    fn candy(&mut self) {
        let l = self.c.mon.level;
        if l >= 100 {
            return;
        }
        let growth = frlg_mon::stats::Growth::MediumSlow;
        self.c.exp = self
            .c
            .exp
            .max(frlg_mon::stats::exp_for_level(growth, (l + 1) as u8));
        self.c.mon.level = l + 1;
        self.restat();
        let learn: Vec<usize> = self.dex.species[self.c.mon.species]
            .learnset
            .iter()
            .filter(|(lv, _)| *lv == l + 1)
            .map(|x| x.1)
            .collect();
        for mv in learn {
            self.learn(mv, false);
        }
    }

    /// Field rules until none matches.
    fn field(&mut self, rules: &[Rule]) {
        for _ in 0..8 {
            let o = self.field_obs();
            let Some(a) = self.e.field_action(rules, &o) else {
                return;
            };
            match a {
                Act::Item(i) => self.use_item(&i),
                Act::PoisonWalk(n) => {
                    let target = self.e.num(&n) as i32;
                    let lost = (self.c.mon.hp - target).max(0);
                    self.c.mon.hp -= lost;
                    self.clock += lost as f64 * self.ctx_poison();
                }
                _ => return,
            }
        }
    }

    fn ctx_poison(&self) -> f64 {
        POISON_S.with(|p| p.get())
    }

    fn use_item(&mut self, i: &str) {
        if self.have(i) == 0 {
            return;
        }
        self.add(i, -1);
        let m = &mut self.c.mon;
        match i {
            "ITEM_POTION" => m.hp = (m.hp + 20).min(m.max_hp),
            "ITEM_SUPER_POTION" => m.hp = (m.hp + 50).min(m.max_hp),
            "ITEM_ANTIDOTE" => {
                if matches!(m.status, Status1::Poison | Status1::Toxic(_)) {
                    m.status = Status1::None
                }
            }
            "ITEM_PARLYZ_HEAL" if m.status == Status1::Paralysis => m.status = Status1::None,
            "ITEM_AWAKENING" if matches!(m.status, Status1::Sleep(_)) => m.status = Status1::None,
            _ => {}
        }
        self.clock += ITEM_FIELD_S;
    }

    /// The policy closure's observation.
    #[allow(clippy::too_many_arguments)]
    fn battle_obs(
        &self,
        me: &Mon,
        foe: &Mon,
        foe_turns: u32,
        turn: u32,
        trainer: Option<&str>,
        bag: &[(String, u32)],
        balls: u32,
        t0: f64,
        last_turn: &crate::battle::TurnFacts,
    ) -> Obs {
        let mut o = self.field_obs();
        o.party = vec![self.me_obs(me)];
        o.bag = bag.to_vec();
        o.timer_s = t0 + turn as f64 * CAL_TURN.with(|c| c.get());
        o.battle = Some(BattleObs {
            trainer: trainer.map(str::to_string),
            foe_species: self.dex.species[foe.species].name.clone(),
            foe_level: foe.level,
            foe_status: status_name(foe.status).into(),
            foe_bar_px: bar_px(foe.hp, foe.max_hp),
            foe_turns,
            turn: turn.saturating_sub(1),
            active: 0,
            last: (foe_turns > 0).then(|| {
                TurnObs {
                    foe_move: foe.last_move.map(|m| self.dex.moves[m].name.clone()),
                    ..Default::default()
                }
                .with_facts(last_turn)
            }),
            balls_thrown: balls,
            stages: me.stages,
            foe_stages: foe.stages,
        });
        o
    }
}

/// The starter procedure's wall-clock constants (external claims from Main97's streams):
/// reset to the next title press, median 50.5 s; a miss verdict, mean 10.5 s; the menu hold on a hit,
/// median 17.5 s (`video-analysis/main97-frame-check.md`); New Game to the bedroom card 26.8 + 19.3 s
/// and the card check about 2.5 s, the stream at about 64 indices a second at the ball
/// (`main97-tid-starter.md` 4-5). The stats-screen check, 8 s, is a guess.
const RESET_TO_PRESS_S: f64 = 50.5;
const MISS_VERDICT_S: f64 = 10.5;
const HIT_HOLD_S: f64 = 17.5;
const NEW_GAME_TO_CARD_S: f64 = 46.1;
const CARD_S: f64 = 2.5;
const INDICES_PER_S: f64 = 64.0;
const STATS_CHECK_S: f64 = 8.0;

/// The earliest target of a trainer ID: `gRngValue` = TID (`naming_screen.c:716-723`), FRAME n = the n-th
/// `Random()` after it gives the PID low half, then PID high and the two IV words
/// (`decompiled/src/pokemon.c:1778,1836-1852`; LCG `random.c:9-13`). `None`: a dead ID.
pub fn tid_target(tid: u32, t: &super::schema::StarterTarget) -> Option<(u32, [u32; 6], u8)> {
    let step = |x: u32| x.wrapping_mul(1_103_515_245).wrapping_add(24_691);
    let mut x = tid;
    for _ in 0..t.frame_lo.saturating_sub(1) {
        x = step(x);
    }
    let natures: Vec<u8> = t
        .natures
        .iter()
        .filter_map(|n| crate::manip::nature_index(n))
        .collect();
    for f in t.frame_lo..=t.frame_hi {
        let s1 = step(x);
        let s2 = step(s1);
        let s3 = step(s2);
        let s4 = step(s3);
        let pid = ((s2 >> 16) << 16) | (s1 >> 16);
        let (w1, w2) = (s3 >> 16, s4 >> 16);
        // HP, Atk, Def, Spe, SpA, SpD.
        let ivs = [
            w1 & 31,
            (w1 >> 5) & 31,
            (w1 >> 10) & 31,
            w2 & 31,
            (w2 >> 5) & 31,
            (w2 >> 10) & 31,
        ];
        let nat = (pid % 25) as u8;
        if natures.contains(&nat) && ivs.iter().zip(t.min_iv).all(|(&v, m)| v >= m) {
            return Some((f, ivs, nat));
        }
        x = s1;
    }
    None
}

/// Seconds for a field item from the bag (menu in and out). Guess, labelled in DESIGN.md.
const ITEM_FIELD_S: f64 = 4.0;

thread_local! {
    static POISON_S: std::cell::Cell<f64> = const { std::cell::Cell::new(1.2) };
    static CAL_TURN: std::cell::Cell<f64> = const { std::cell::Cell::new(6.0) };
}

/// Map a playbook action to the battle engine's (`None`: leave the fight: ball or run).
fn to_action(dex: &Dex, a: &Act) -> Option<Action> {
    match a {
        Act::Move(m) => dex.move_index(m).map(|&i| Action::Move(i)),
        Act::Item(i) => match i.as_str() {
            "ITEM_POTION" | "ITEM_SUPER_POTION" => Some(Action::Heal),
            "ITEM_ANTIDOTE" | "ITEM_PARLYZ_HEAL" | "ITEM_FULL_HEAL" => Some(Action::Cure),
            "ITEM_AWAKENING" => Some(Action::Awaken),
            _ => None,
        },
        _ => None,
    }
}

struct FightRes {
    won: bool,
    /// Left the fight with this foe (ball or run).
    left: Option<(Mon, Act)>,
    turns: u32,
}

/// One battle against `foes` with the engine choosing. `wild` decides the catch/run exits.
#[allow(clippy::too_many_arguments)]
fn play_fight(
    st: &mut St,
    sec: &Section,
    trainer: Option<&str>,
    foes: &[Mon],
    ai: u32,
    ai_heals: u32,
    enc: Option<&EncDecision>,
    mem: &mut BattleMem,
    resume: Option<Mon>,
) -> FightRes {
    let dex = st.dex;
    let tac = Tactics {
        heal: 20,
        rollouts: 0,
        ..Tactics::default()
    };
    let t0 = st.clock;
    let mut me = st.c.mon.clone();
    let mut bag = st.bag.clone();
    let mut exit: Option<Act> = None;
    let forced = resume.as_ref().map(|_| Action::Switch);
    let wild = trainer.is_none();
    let mut game = std::mem::replace(&mut st.game, GameRng::from_u32(0));
    let mut g = st.grow_state();
    let ctx = st.ctx;
    let mut ko = |m: &mut Mon, sp: usize, lv: u32| grow(dex, ctx, &mut g, m, sp, lv, !wild);
    let out = {
        let st_ro: &St = st;
        let mut pol = |v: &battle::PolicyView| -> Option<Action> {
            let o = st_ro.battle_obs(
                v.me,
                v.foe,
                v.foe_turns,
                v.turn,
                trainer,
                &bag,
                mem.balls,
                t0,
                &v.last_turn,
            );
            let a = match (trainer, enc) {
                (Some(t), _) => st_ro.e.trainer_action(sec, t, &o, mem),
                (None, Some(d)) => st_ro.e.wild_action(d, &o, mem),
                (None, None) => Act::Run,
            };
            mem.note(&a);
            if let Act::Item(i) = &a {
                if let Some(b) = bag.iter_mut().find(|(n, _)| n == i) {
                    b.1 = b.1.saturating_sub(1);
                }
            }
            match to_action(dex, &a) {
                Some(x) => Some(x),
                None if wild => {
                    exit = Some(a);
                    None
                }
                // A trainer battle: the best damaging move (the controller's fallback).
                None => me_best(dex, v.me, v.foe).map(Action::Move),
            }
        };
        battle::fight_policy(
            dex,
            &mut me,
            &tac,
            foes,
            ai,
            ai_heals,
            wild,
            &mut game,
            resume,
            forced,
            &mut pol,
            Some(&mut ko),
        )
    };
    st.game = game;
    st.bag = bag;
    st.turns += out.turns;
    st.clock += out.turns as f64 * CAL_TURN.with(|c| c.get());
    // Exp was given at each faint (`on_ko`); the battle's carry is the new state. Stat stages and other
    // volatile state end with the battle.
    st.c.exp = g.exp;
    st.c.evs = g.evs;
    let keep_status = me.status;
    let mut m = st.c.mon.clone();
    m.level = me.level;
    m.hp = me.hp;
    m.max_hp = me.max_hp;
    m.stat = me.stat;
    m.moves = me.moves.clone();
    m.pp = me.pp.clone();
    m.status = keep_status;
    m.persim = me.persim;
    st.c.mon = m;
    st.restat();
    FightRes {
        won: out.won,
        left: out.left.map(|m| (m, exit.unwrap_or(Act::Run))),
        turns: out.turns,
    }
}

fn me_best(dex: &Dex, me: &Mon, foe: &Mon) -> Option<usize> {
    me.moves
        .iter()
        .enumerate()
        .filter(|&(i, &mv)| me.pp.get(i).is_none_or(|&p| p > 0) && dex.moves[mv].power > 0)
        .max_by_key(|&(_, &mv)| battle::damage_range(dex, me, foe, mv).1)
        .map(|(_, &mv)| mv)
}

/// A wild encounter: species and level from the table, the engine's decision, the fight.
fn wild_battle(st: &mut St, sec: &Section, site: &str, cal: &Calib) -> Result<(), End> {
    let dex = st.dex;
    let Some((_, slots, weights)) = dex.area(site, Area::Land, true, "none") else {
        return Ok(());
    };
    let total: u32 = weights.iter().sum();
    let mut r = st.rng.below(total);
    let mut k = 0;
    for (i, w) in weights.iter().enumerate() {
        if r < *w {
            k = i;
            break;
        }
        r -= w;
    }
    let slot = &slots[k];
    // `lo + Random() % (hi - lo + 1)`, both ends included (`decompiled/src/wild_encounter.c:155-174`,
    // `ChooseWildMonLevel`); `Rng::range` is inclusive too (it was `max + 1`: half the wild mons one level
    // too high, a Lv 5 Rattata on Route 1).
    let level = st.rng.range(slot.min, slot.max);
    wild_fight(st, sec, slot.species, level, cal).map(|_| ())
}

/// What one wild battle did (the fidelity check's wild lines).
#[derive(Clone, Copy, Debug, Default)]
pub struct WildOut {
    pub caught: bool,
    pub balls: u32,
    pub ran: bool,
}

/// One wild battle against `species` at `level`: the engine's decision, then the fight, the throws or
/// the run. A death is `Err`. Its action menus cost `cal.wild_turn_s` (a wild exchange has no trainer
/// text and no send-outs; calib v8), the trainer fights' `turn_s` without it.
fn wild_fight(
    st: &mut St,
    sec: &Section,
    species: usize,
    level: u32,
    cal: &Calib,
) -> Result<WildOut, End> {
    let prev = CAL_TURN.with(|c| c.get());
    if let Some(w) = cal.wild_turn_s {
        CAL_TURN.with(|c| c.set(w));
    }
    let r = wild_fight_inner(st, sec, species, level, cal);
    CAL_TURN.with(|c| c.set(prev));
    r
}

fn wild_fight_inner(
    st: &mut St,
    sec: &Section,
    species: usize,
    level: u32,
    cal: &Calib,
) -> Result<WildOut, End> {
    let dex = st.dex;
    let slot_species = species;
    // Six independent IVs (`CreateMon` draws two random words, `decompiled/src/pokemon.c:1836-1852`).
    let ivs = [0; 6].map(|_: u32| st.rng.below(32));
    let mut foe = battle::make_mon(dex, slot_species, level, ivs, [0; 6], 0, 0);
    foe.moves = dex.default_moves(slot_species, level);
    foe.set_pp(dex);
    st.wild += 1;
    let mut o = st.field_obs();
    o.battle = Some(BattleObs {
        foe_species: dex.species[slot_species].name.clone(),
        foe_level: level,
        foe_status: "none".into(),
        foe_bar_px: super::obs::BAR_PX,
        ..Default::default()
    });
    let d = st.e.encounter(sec, &o);
    if st.trace {
        eprintln!(
            "  wild {} Lv{level} at {:.0}s: {:?}",
            dex.species[slot_species].name, st.clock, d
        );
    }
    if d == EncDecision::Run {
        // RUN on the first menu (the escape always succeeds against these early wild mons, which the
        // carry outspeeds: `TryRunFromBattle`, an approximation): the measured whole battle, or the
        // intro plus one menu.
        st.clock += cal.run_battle_s.unwrap_or(cal.wild_s + cal.turn_s);
        return Ok(WildOut {
            ran: true,
            ..Default::default()
        });
    }
    st.clock += cal.wild_s;
    let mut mem = BattleMem::default();
    let mut resume: Option<Mon> = None;
    for _ in 0..30 {
        let foes = [foe.clone()];
        let res = play_fight(
            st,
            sec,
            None,
            &foes,
            0,
            0,
            Some(&d),
            &mut mem,
            resume.take(),
        );
        if st.c.mon.hp <= 0 {
            return Err(End::Death(format!(
                "wild {} in {}",
                dex.species[slot_species].name, sec.id
            )));
        }
        let Some((left, act)) = res.left else {
            return Ok(WildOut {
                balls: mem.balls,
                ..Default::default()
            }); // knocked out
        };
        match act {
            Act::Ball(b) => {
                st.add(&b, -1);
                st.clock += cal.throw_s;
                let mult = match b.as_str() {
                    "ITEM_GREAT_BALL" => 15,
                    "ITEM_ULTRA_BALL" => 20,
                    _ => 10,
                };
                let odds = crate::sim::catch_odds(
                    dex.species[left.species].catch_rate,
                    mult,
                    left.hp.max(0) as u32,
                    left.max_hp as u32,
                    left.status,
                );
                if st.rng.chance(crate::sim::catch_prob(odds)) {
                    st.clock += cal.catch_end_s;
                    let name = dex.species[left.species].name.clone();
                    if st.trace {
                        eprintln!("  caught {name} after {} ball(s)", mem.balls);
                    }
                    if !st.owned.contains(&name) {
                        st.owned.push(name);
                    }
                    return Ok(WildOut {
                        caught: true,
                        balls: mem.balls,
                        ran: false,
                    });
                }
                // The foe acts on the throw's turn.
                resume = Some(left.clone());
                foe = left;
            }
            _ => {
                st.clock += cal.turn_s;
                return Ok(WildOut {
                    balls: mem.balls,
                    ran: true,
                    ..Default::default()
                });
            }
        }
    }
    Ok(WildOut {
        balls: mem.balls,
        ..Default::default()
    })
}

/// One `calib.json` give: an item added, or topped up to a count, unless its playbook switch is off.
fn give(st: &mut St, pb: &Playbook, g: &Give) {
    let on = |p: &String| pb.params.get(p).is_some_and(|&v| v > 0.0);
    if let Some(p) = &g.if_off {
        if pb.params.get(p).is_none_or(|&v| v > 0.0) {
            return;
        }
    }
    if g.if_on.as_ref().is_some_and(|p| !on(p)) {
        return;
    }
    let param = |p: &Option<String>| {
        p.as_ref()
            .and_then(|p| pb.params.get(p))
            .map(|&v| v.max(0.0).round() as u32)
    };
    match param(&g.to_param).or(g.to) {
        Some(to) => {
            let have = st.have(&g.item);
            if have < to {
                st.add(&g.item, to as i64 - have as i64);
            }
        }
        None => st.add(&g.item, param(&g.n_param).unwrap_or(g.n) as i64),
    }
}

/// Encounter checks on one map: the 5 % cooldown gate for the first `8 - rate/10` checks after a map
/// load or a battle, then `rate * 16 / 1600` per check (`wild_encounter.c:309-332,673-755`).
fn encounters(st: &mut St, sec: &Section, enc: &EncCal, cal: &Calib) -> Result<(), End> {
    if let Some(n) = enc.fixed {
        for _ in 0..n {
            wild_battle(st, sec, &enc.site, cal)?;
        }
        return Ok(());
    }
    let Some((rate, _, _)) = st.dex.area(&enc.site, Area::Land, true, "none") else {
        return Ok(());
    };
    let p = rate as f64 * 16.0 / 1600.0;
    let cd = if rate < 10 { 8 } else { 8 - rate / 10 };
    let mut since = 0u32;
    for _ in 0..enc.checks {
        let gate = since >= cd || st.rng.chance(0.05);
        since += 1;
        if gate && st.rng.chance(p) {
            wild_battle(st, sec, &enc.site, cal)?;
            since = 0;
        }
    }
    Ok(())
}

/// The hunts of `sec` that run after `key` (a stage, or a trainer fought in the stage): the field rules
/// `pre`, the walk to the grass (`calib.json` `hunt_detour_s`, keyed `after:site`), then encounter checks
/// until the species are owned or `max_s` of walking is spent.
fn run_hunts(st: &mut St, sec: &Section, key: &str, cal: &Calib) -> Result<(), End> {
    for h in sec.hunts.iter().filter(|h| h.after == key) {
        let e = st.e;
        if e.num(&h.max_s) <= 0.0 || (!h.full && h.species.iter().all(|s| st.owned.contains(s))) {
            continue;
        }
        let pre = h.pre.clone();
        st.field(&pre);
        let o = st.field_obs();
        if !e.cond(&h.when, &o) {
            continue;
        }
        st.clock += cal
            .hunt_detour_s
            .get(&format!("{}:{}", h.after, h.site))
            .copied()
            .unwrap_or(0.0);
        let h0 = st.clock;
        let r = hunt_checks(st, sec, h, e.num(&h.max_s), cal);
        st.hunt_s += st.clock - h0;
        r?;
    }
    Ok(())
}

/// Pace in a hunt's grass: one encounter check per turn or step (the controller paces two tiles, and a
/// turn in place checks too: `decompiled/src/field_control_avatar.c:138-142`), each check the game's
/// (`TryStandardWildEncounter`, `decompiled/src/wild_encounter.c:707-776`): the cooldown of
/// `8 - rate / 10` checks after a battle, passed early on `Random() % 100 < 5`; the 60 % gate on the first
/// check (the step into the grass, `:348-353,371`); then the rate test on the private LCG from the setup's
/// seed, `rate * 16 + buff * 16 / 200` against `WildEncounterRandom() % 1600`, the buff growing by the rate
/// on a miss (`:302-332,778-784`); a battle resets both (`:765-768`). The species is `Random()`, here the
/// simulator's draw. `max_s` bounds the walking (8 frames a check, the controller's step budget).
fn hunt_checks(st: &mut St, sec: &Section, h: &Hunt, max_s: f64, cal: &Calib) -> Result<(), End> {
    let Some((rate, _, _)) = st.dex.area(&h.site, Area::Land, true, "none") else {
        return Ok(());
    };

    let cd = if rate >= 80 {
        0
    } else if rate < 10 {
        8
    } else {
        8 - rate / 10
    };
    let check_s = cal.hunt_check_s.unwrap_or(8.0 / FPS);
    let budget = (max_s * FPS / 8.0) as u32;
    let (mut since, mut buff) = (0u32, 0u32);
    for n in 0..budget {
        if !h.full && h.species.iter().all(|s| st.owned.contains(s)) {
            break;
        }
        st.clock += check_s;
        st.hunt_checks += 1;
        if n == 0 && !st.rng.chance(0.60) {
            continue;
        }
        if since < cd {
            since += 1;
            if !st.rng.chance(0.05) {
                continue;
            }
        }
        let v = st.wild_roll();
        if v % 1600 < (rate * 16 + buff * 16 / 200).min(1600) {
            since = 0;
            buff = 0;
            wild_battle(st, sec, &h.site, cal)?;
        } else {
            buff += rate;
        }
    }
    Ok(())
}

/// The trainer's party as the battle engine builds it.
fn trainer_party(dex: &Dex, t: &str) -> (Vec<Mon>, u32, u32) {
    let f = dex.fight(t);
    let foes = f.full.iter().map(|m| battle::enemy_mon(dex, m)).collect();
    (foes, f.ai, f.heals.saturating_sub(f.cures))
}

/// One attempt from power-on to the end of the playbook (or a death or reset).
pub fn attempt(
    pb: &Playbook,
    dex: &Dex,
    ctx: &crate::sim::Ctx,
    cal: &Calib,
    seed: u64,
    k: u64,
    trace: bool,
) -> AttemptRes {
    POISON_S.with(|p| p.set(cal.poison_s_per_hp));
    CAL_TURN.with(|c| c.set(cal.turn_s));
    let e = Engine::new(pb, dex);
    let mut rng = Rng::new(seed, k, 0x9B00);
    // Off the timer: the title press and the TID procedure (`video-analysis/main97-tid-starter.md` 5,
    // `main97-frame-check.md`), until a kept starter.
    let p_title = pb.params.get("title_hit").copied().unwrap_or(0.5);
    let p_ball = pb.params.get("ball_hit").copied().unwrap_or(0.5);
    let starter_base = cal
        .stages
        .iter()
        .find(|s| s.stage == "starter")
        .map_or(120.0, |s| s.base_s);
    let mut off = 0.0;
    let (idle, ivs, nature) = loop {
        off += RESET_TO_PRESS_S;
        if !rng.chance(p_title) {
            off += MISS_VERDICT_S;
            continue;
        }
        off += HIT_HOLD_S;
        let tid = rng.below(65536);
        match tid_target(tid, &pb.setup.starter) {
            None => off += NEW_GAME_TO_CARD_S + CARD_S,
            Some((f, ivs, nat)) => {
                let wait = (f - pb.setup.starter.frame_lo) as f64 / INDICES_PER_S;
                if rng.chance(p_ball) {
                    break (wait + CARD_S, ivs, nat);
                }
                off += starter_base + CARD_S + wait + STATS_CHECK_S;
            }
        }
    };
    let sq = dex.id(&pb.starter);
    let mut mon = battle::make_mon(dex, sq, 5, ivs, [0; 6], nature, 0);
    mon.moves = dex.default_moves(sq, 5);
    mon.set_pp(dex);
    let game = GameRng::from_u32(rng.next_u64() as u32);
    let mut st = St {
        dex,
        e,
        ctx,
        rng,
        game,
        c: Carry {
            mon,
            exp: frlg_mon::stats::exp_for_level(frlg_mon::stats::Growth::MediumSlow, 5),
            ivs,
            evs: [0; 6],
            nature,
        },
        bag: vec![],
        owned: vec![pb.starter.clone()],
        lost: vec![],
        clock: idle,
        badges: 0,
        starter: StarterObs {
            nature: frlg_mon::stats::NATURE_NAMES[nature as usize].to_string(),
            ivs,
        },
        wild: 0,
        turns: 0,
        hunt_s: 0.0,
        hunt_checks: 0,
        wild_seed: pb.setup.wild_seed,
        wild_idx: 0,
        wild_state: pb.setup.wild_seed,
        trace,
        fights: vec![],
    };
    let order: Vec<&str> = cal.stages.iter().map(|s| s.stage.as_str()).collect();
    let mut splits = vec![];
    let fin = |st: &St, end: End, splits: Vec<(String, f64)>| AttemptRes {
        end,
        timer_s: st.clock,
        wall_s: off + st.clock,
        off_s: off,
        splits,
        level: st.c.mon.level,
        owned: st.owned.clone(),
        wild: st.wild,
        turns: st.turns,
        lost: st.lost.clone(),
        hunt_s: st.hunt_s,
        hunt_checks: st.hunt_checks,
        fights: st.fights.clone(),
    };
    let mut sec_i = 0usize;
    let scope = &pb.sections[..sim_scope(pb, cal)];
    for sc in &cal.stages {
        let Some(sec) = scope.get(sec_i) else {
            break;
        };
        if e.section_index_for(&order, &sc.stage) != Some(sec_i) {
            continue;
        }
        let noise = 1.0 + cal.base_cv * (st.rng.f64() * 2.0 - 1.0) * 3f64.sqrt();
        st.clock += sc.base_s * noise;
        CAL_TURN.with(|c| c.set(sc.turn_s.unwrap_or(cal.turn_s)));
        for (param, on_s, off_s) in &sc.param_s {
            let on = pb.params.get(param).is_none_or(|&v| v > 0.0);
            st.clock += if on { *on_s } else { *off_s };
        }
        for g in sc.give.iter().filter(|g| !g.after) {
            give(&mut st, pb, g);
        }
        // Field poison during the stage's walk (the controller's guard cures at 3 HP).
        if matches!(st.c.mon.status, Status1::Poison | Status1::Toxic(_)) && sc.stage != "brock" {
            let lost = (sc.base_s / cal.poison_s_per_hp) as i32;
            if st.c.mon.hp - lost <= 3 {
                if st.have("ITEM_ANTIDOTE") > 0 {
                    st.c.mon.hp = (st.c.mon.hp - lost).max(3).min(st.c.mon.hp);
                    st.use_item("ITEM_ANTIDOTE");
                } else if st.have("ITEM_POTION") > 0 {
                    st.c.mon.hp = (st.c.mon.hp - lost).max(6).min(st.c.mon.hp);
                    st.use_item("ITEM_POTION");
                } else {
                    return fin(
                        &st,
                        End::Death(format!("field poison in {}", sc.stage)),
                        splits,
                    );
                }
            } else {
                st.c.mon.hp -= lost;
            }
        }
        for enc in sc.enc.iter().filter(|e| !e.after) {
            if let Err(end) = encounters(&mut st, sec, enc, cal) {
                return fin(&st, end, splits);
            }
        }
        for t in &sc.trainers {
            let o = st.field_obs();
            if !e.fight_trainer(sec, t, &o) {
                continue;
            }
            if e.trainer(sec, t).is_some_and(|p| p.optional) {
                st.clock += cal.optional_s.get(t).copied().unwrap_or(0.0);
            }
            if let Some(tp) = e.trainer(sec, t) {
                let pre = tp.pre.clone();
                st.field(&pre);
            }
            let (foes, ai, heals) = trainer_party(dex, t);
            if trace {
                eprintln!(
                    "  before {t}: Lv{} {}/{} HP, potions {}, moves {:?}",
                    st.c.mon.level,
                    st.c.mon.hp,
                    st.c.mon.max_hp,
                    st.have("ITEM_POTION"),
                    st.c.mon
                        .moves
                        .iter()
                        .map(|&m| dex.moves[m].name.trim_start_matches("MOVE_"))
                        .collect::<Vec<_>>()
                );
            }
            let mut log = FightLog {
                trainer: t.clone(),
                level: st.c.mon.level,
                exp: st.c.exp,
                hp: st.c.mon.hp,
                max_hp: st.c.mon.max_hp,
                potions: st.have("ITEM_POTION"),
                water_gun: st.c.mon.moves.contains(&dex.move_id("MOVE_WATER_GUN")),
                won: false,
                turns: 0,
            };
            let mut mem = BattleMem::default();
            let res = play_fight(
                &mut st,
                sec,
                Some(t),
                &foes,
                ai,
                heals,
                None,
                &mut mem,
                None,
            );
            if trace {
                eprintln!(
                    "  {t}: won {} in {} turns at {:.0}s, Lv{} {}/{} HP",
                    res.won, res.turns, st.clock, st.c.mon.level, st.c.mon.hp, st.c.mon.max_hp
                );
            }
            // The lab rival is an early-rival battle: losing it continues the game
            // (`decompiled/src/battle_setup.c:905-915`, `CB2_EndTrainerBattle`), and the script heals
            // the party after it either way (`PalletTown_ProfessorOaksLab/scripts.inc:467-468`).
            // `RIVAL_BATTLE_TUTORIAL` (3) includes `RIVAL_BATTLE_HEAL_AFTER` (1)
            // (`decompiled/include/constants/battle.h:72-73`), so the loss heals instead of whiting out;
            // no exp (the rival's mon did not faint) and no prize money. The playbook's reset rules see
            // the loss (`Cond::Lost`).
            log.won = res.won && st.c.mon.hp > 0;
            log.turns = res.turns;
            st.fights.push(log);
            let early_rival = t.starts_with("TRAINER_RIVAL_OAKS_LAB");
            if (!res.won || st.c.mon.hp <= 0) && !early_rival {
                return fin(&st, End::Death(format!("{t} in {}", sec.id)), splits);
            }
            if early_rival && (!res.won || st.c.mon.hp <= 0) {
                st.lost.push(t.clone());
            }
            st.c.mon.hp = st.c.mon.hp.max(0);
            match t.as_str() {
                "TRAINER_LEADER_BROCK" => st.badges |= 1,
                "TRAINER_LEADER_MISTY" => st.badges |= 2,
                _ => {}
            }
            st.restat();
            // Hunts right after this trainer (Main97's Route 3 Spearow, after James).
            if let Err(end) = run_hunts(&mut st, sec, t, cal) {
                return fin(&st, end, splits);
            }
        }
        for g in sc.give.iter().filter(|g| g.after) {
            give(&mut st, pb, g);
        }
        for enc in sc.enc.iter().filter(|e| e.after) {
            if let Err(end) = encounters(&mut st, sec, enc, cal) {
                return fin(&st, end, splits);
            }
        }
        if let Some(mv) = &sc.teach {
            let i = dex.move_id(mv);
            st.learn(i, true);
        }
        if sc.hold.as_deref() == Some("ITEM_PERSIM_BERRY") {
            st.c.mon.persim = true;
        }
        if let Some((name, secs)) = &sc.branch_heal {
            let o = st.field_obs();
            if e.branch(sec, name, &o) {
                st.clock += secs;
                st.c.mon.hp = st.c.mon.max_hp;
                st.c.mon.status = Status1::None;
                st.c.mon.set_pp(dex);
            }
        }
        if sc.heal {
            st.c.mon.hp = st.c.mon.max_hp;
            st.c.mon.status = Status1::None;
            st.c.mon.set_pp(dex);
        }
        let mut candies = sc.candy;
        if let Some((param, secs)) = &sc.hidden_candy {
            if pb.params.get(param).is_some_and(|&v| v > 0.0) {
                candies += 1;
                st.clock += secs;
            }
        }
        for _ in 0..candies {
            st.candy();
        }
        // The wild LCG at the stage end (`calib.json`: the played index, or the rolls of the stage's walk).
        if !sc.wild_idx.is_empty() {
            let i = sc.wild_idx[st.rng.below(sc.wild_idx.len() as u32) as usize];
            st.set_wild_idx(i);
        }
        if !sc.wild_rolls.is_empty() {
            let n = sc.wild_rolls[st.rng.below(sc.wild_rolls.len() as u32) as usize];
            for _ in 0..n {
                st.wild_roll();
            }
        }
        // Hunts after this stage.
        if let Err(end) = run_hunts(&mut st, sec, &sc.stage, cal) {
            return fin(&st, end, splits);
        }
        if sc.stage == sec.until {
            let fr = sec.field.clone();
            st.field(&fr);
            let o = st.field_obs();
            splits.push((sec.id.clone(), st.clock));
            if trace {
                eprintln!(
                    "section {} at {:.0}s: Lv{} {}/{} HP {:?}, moves {:?}, bag {:?}, owned {:?}",
                    sec.id,
                    st.clock,
                    st.c.mon.level,
                    st.c.mon.hp,
                    st.c.mon.max_hp,
                    st.c.mon.status,
                    st.c.mon
                        .moves
                        .iter()
                        .map(|&m| dex.moves[m].name.as_str())
                        .collect::<Vec<_>>(),
                    st.bag,
                    st.owned
                );
            }
            if let Some(r) = e.reset(sec, &o) {
                return fin(&st, End::Reset(r), splits);
            }
            sec_i += 1;
        }
    }
    fin(&st, End::Done, splits)
}

/// How many leading sections the simulator plays: those whose `until` is a calibrated stage
/// (`calib.json` ends at Misty). Sections past it (`playbook/EXTEND.md`, the base case to the second
/// Hall of Fame) are tier-1 only, so (a) and (b) stay those of the sections up to Misty.
pub fn sim_scope(pb: &Playbook, cal: &Calib) -> usize {
    pb.sections
        .iter()
        .position(|sec| !cal.stages.iter().any(|s| s.stage == sec.until))
        .unwrap_or(pb.sections.len())
}

/// Many attempts: the (b) numbers.
pub struct Summary {
    pub n: u64,
    pub done: u64,
    pub deaths: u64,
    pub resets: u64,
    pub misty: Vec<f64>,
    pub wall_s: f64,
    pub spearow: u64,
    /// Attempts that lost the lab rival, and those of them that beat Misty.
    pub lab_lost: u64,
    pub lab_lost_done: u64,
    /// Mean hunt seconds of the attempts that beat Misty.
    pub hunt_s: f64,
    /// (hunt seconds, encounter checks) of the attempts that beat Misty and hunted.
    pub hunts: Vec<(f64, u32)>,
    pub death_at: std::collections::BTreeMap<String, u64>,
    pub reset_at: std::collections::BTreeMap<String, u64>,
    /// Section end times of the attempts that beat Misty, in section order.
    pub sections: Vec<(String, Vec<f64>)>,
}

impl Summary {
    pub fn pct(&self, q: f64) -> f64 {
        if self.misty.is_empty() {
            return f64::NAN;
        }
        let mut v = self.misty.clone();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v[((v.len() - 1) as f64 * q).round() as usize]
    }

    pub fn text(&self) -> String {
        let mm = |s: f64| format!("{}:{:04.1}", (s / 60.0) as u32, s % 60.0);
        let mut t = format!(
            "attempts {}: Misty beaten {} ({:.1} %), deaths {} ({:.1} %), resets {} ({:.1} %)\n\
             time at Misty: p10 {} p50 {} p90 {} (mean {})\n\
             Spearow owned at Misty: {:.1} % (hunt time of those: mean {:.1} s)\n\
             lab rival lost: {} ({:.2} %), {} of them beat Misty\n\
             wall seconds per attempt {:.0}, per Misty beaten {:.0}\n",
            self.n,
            self.done,
            100.0 * self.done as f64 / self.n as f64,
            self.deaths,
            100.0 * self.deaths as f64 / self.n as f64,
            self.resets,
            100.0 * self.resets as f64 / self.n as f64,
            mm(self.pct(0.1)),
            mm(self.pct(0.5)),
            mm(self.pct(0.9)),
            mm(self.misty.iter().sum::<f64>() / self.misty.len().max(1) as f64),
            100.0 * self.spearow as f64 / self.done.max(1) as f64,
            self.hunt_s,
            self.lab_lost,
            100.0 * self.lab_lost as f64 / self.n as f64,
            self.lab_lost_done,
            self.wall_s / self.n as f64,
            self.wall_s / self.done.max(1) as f64,
        );
        for (id, v) in &self.sections {
            let mut v = v.clone();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let q = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
            t.push_str(&format!(
                "  section {id:<10} end p10 {} p50 {} p90 {}\n",
                mm(q(0.1)),
                mm(q(0.5)),
                mm(q(0.9))
            ));
        }
        if !self.hunts.is_empty() {
            let mut v: Vec<f64> = self.hunts.iter().map(|h| h.0).collect();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let q = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
            let checks = self.hunts.iter().map(|h| h.1 as f64).sum::<f64>() / v.len() as f64;
            t.push_str(&format!(
                "  hunts (Misty beaters that hunted: {}): mean {:.1} s, p10 {:.1} p50 {:.1} p90 {:.1}, {checks:.1} checks\n",
                v.len(),
                v.iter().sum::<f64>() / v.len() as f64,
                q(0.1),
                q(0.5),
                q(0.9)
            ));
        }
        for (k, v) in &self.death_at {
            t.push_str(&format!("  death {k}: {v}\n"));
        }
        for (k, v) in &self.reset_at {
            t.push_str(&format!("  reset {k}: {v}\n"));
        }
        t
    }
}

pub fn summarize(results: &[AttemptRes]) -> Summary {
    let mut s = Summary {
        n: results.len() as u64,
        done: 0,
        deaths: 0,
        resets: 0,
        misty: vec![],
        wall_s: 0.0,
        spearow: 0,
        lab_lost: 0,
        lab_lost_done: 0,
        hunt_s: 0.0,
        hunts: vec![],
        death_at: Default::default(),
        reset_at: Default::default(),
        sections: vec![],
    };
    for r in results {
        s.wall_s += r.wall_s;
        let lab = !r.lost.is_empty();
        s.lab_lost += lab as u64;
        match &r.end {
            End::Done => {
                s.lab_lost_done += lab as u64;
                s.hunt_s += r.hunt_s;
                if r.hunt_s > 0.0 {
                    s.hunts.push((r.hunt_s, r.hunt_checks));
                }
                for (id, t) in &r.splits {
                    match s.sections.iter_mut().find(|x| &x.0 == id) {
                        Some(x) => x.1.push(*t),
                        None => s.sections.push((id.clone(), vec![*t])),
                    }
                }
                s.done += 1;
                s.misty.push(r.timer_s);
                if r.owned.iter().any(|o| o == "SPECIES_SPEAROW") {
                    s.spearow += 1;
                }
            }
            End::Death(w) => {
                s.deaths += 1;
                *s.death_at.entry(w.clone()).or_default() += 1;
            }
            End::Reset(w) => {
                s.resets += 1;
                *s.reset_at.entry(w.clone()).or_default() += 1;
            }
        }
    }
    s.hunt_s /= s.done.max(1) as f64;
    s
}

/// Per trainer, over every attempt that reached the fight: the carry's level distribution, exp, HP,
/// Torrent at the start (HP <= max / 3, `decompiled/src/pokemon.c:2500-2501`), Potions, Water Gun known,
/// the win rate and turns (`pbsim --fights`, the exp audit).
pub fn fights_text(results: &[AttemptRes]) -> String {
    let mut order: Vec<String> = vec![];
    let mut by: std::collections::HashMap<String, Vec<&FightLog>> = Default::default();
    for r in results {
        for f in &r.fights {
            if !by.contains_key(&f.trainer) {
                order.push(f.trainer.clone());
            }
            by.entry(f.trainer.clone()).or_default().push(f);
        }
    }
    let mut t = String::from(
        "  fight                         reached  levels (share)            exp   HP %  in T  Potions  WGun  won     turns\n",
    );
    for k in &order {
        let v = &by[k];
        let n = v.len() as f64;
        let mut lv: std::collections::BTreeMap<u32, u32> = Default::default();
        for f in v {
            *lv.entry(f.level).or_default() += 1;
        }
        let lvs = lv
            .iter()
            .filter(|(_, &c)| c as f64 / n >= 0.01)
            .map(|(l, c)| format!("{l}:{:.0}", 100.0 * *c as f64 / n))
            .collect::<Vec<_>>()
            .join(" ");
        let mean = |g: &dyn Fn(&FightLog) -> f64| v.iter().map(|f| g(f)).sum::<f64>() / n;
        t.push_str(&format!(
            "  {:<30} {:>6}  {:<24} {:>5.0} {:>5.0} {:>5.0} {:>8.2} {:>5.0} {:>6.1} {:>6.1}\n",
            k.trim_start_matches("TRAINER_"),
            v.len(),
            lvs,
            mean(&|f| f.exp as f64),
            mean(&|f| 100.0 * f.hp as f64 / f.max_hp.max(1) as f64),
            mean(&|f| 100.0 * (f.hp <= f.max_hp / 3) as u32 as f64),
            mean(&|f| f.potions as f64),
            mean(&|f| 100.0 * f.water_gun as u32 as f64),
            mean(&|f| 100.0 * f.won as u32 as f64),
            mean(&|f| f.turns as f64),
        ));
    }
    t
}

/// Run `n` attempts in parallel.
pub fn run_many(
    pb: &Playbook,
    dex: &Dex,
    plan: &crate::eval::Plan,
    cal: &Calib,
    seed: u64,
    n: u64,
) -> Vec<AttemptRes> {
    use rayon::prelude::*;
    (0..n)
        .into_par_iter()
        .map_init(
            || plan.ctx(),
            |ctx, k| attempt(pb, dex, ctx, cal, seed, k, false),
        )
        .collect()
}

/// A battle's starting state as the controller logged it (`play::pbook::start_dump`, event `pbstart`).
#[derive(Deserialize, Clone, Debug)]
pub struct StartState {
    pub species: String,
    pub level: u32,
    pub exp: u32,
    pub hp: i32,
    pub max_hp: i32,
    /// `STATUS1_*` bits.
    pub status: u32,
    pub nature: u8,
    pub ivs: [u32; 6],
    pub evs: [u32; 6],
    /// Atk, Def, Spe, SpA, SpD as the game holds them.
    pub stats: [i32; 5],
    pub moves: Vec<(String, u32)>,
    #[serde(default)]
    pub held: String,
    pub bag: Vec<(String, u32)>,
    #[serde(default)]
    pub owned: Vec<String>,
    pub badges: u8,
    pub timer: f64,
}

/// One simulated fight from a [`StartState`].
#[derive(Clone, Debug)]
pub struct FightOut {
    pub won: bool,
    pub turns: u32,
    /// The lead's HP and max HP after the battle.
    pub hp: i32,
    pub max_hp: i32,
    pub potions: u32,
}

/// `STATUS1_*` bits as the battle engine's status (`decompiled/include/constants/battle.h`).
fn status_from_bits(b: u32) -> Status1 {
    if b & 7 != 0 {
        Status1::Sleep((b & 7) as u8)
    } else if b & (1 << 7) != 0 {
        Status1::Toxic(1)
    } else if b & (1 << 3) != 0 {
        Status1::Poison
    } else if b & (1 << 4) != 0 {
        Status1::Burn
    } else if b & (1 << 5) != 0 {
        Status1::Freeze
    } else if b & (1 << 6) != 0 {
        Status1::Paralysis
    } else {
        Status1::None
    }
}

/// The fidelity check (`frlg-human pbfid`): replay `trainer`'s fight from a played starting state `n`
/// times in the simulator's battle engine under the same playbook rules (`play_fight`, the same path an
/// attempt uses). The second value lists stat mismatches between the rebuilt mon and the game's.
pub fn replay_fight(
    pb: &Playbook,
    dex: &Dex,
    ctx: &crate::sim::Ctx,
    s: &StartState,
    trainer: &str,
    n: u64,
    seed: u64,
) -> (Vec<FightOut>, Vec<String>) {
    let Some(sec) = pb
        .sections
        .iter()
        .find(|sec| sec.trainers.iter().any(|t| t.trainer == trainer))
    else {
        return (vec![], vec![format!("{trainer} is in no section")]);
    };
    if !dex.has_species(&s.species) || !s.moves.iter().all(|(m, _)| dex.has_move(m)) {
        return (
            vec![],
            vec![format!("unreadable lead {} {:?}", s.species, s.moves)],
        );
    }
    let sp = dex.id(&s.species);
    let mut mon = battle::make_mon(dex, sp, s.level, s.ivs, s.evs, s.nature, s.badges);
    let mut notes = vec![];
    if mon.stat != s.stats || mon.max_hp != s.max_hp {
        notes.push(format!(
            "rebuilt stats {:?} / {} HP, game {:?} / {} HP",
            mon.stat, mon.max_hp, s.stats, s.max_hp
        ));
    }
    // An exp outside the level's band is a bad read (the logs before the `ram::read_mon` fix of
    // 2026-11-27 read some in-battle blocks with the wrong key): the level's floor instead.
    let growth = frlg_mon::stats::Growth::MediumSlow;
    let lo = frlg_mon::stats::exp_for_level(growth, s.level as u8);
    let hi = frlg_mon::stats::exp_for_level(growth, (s.level + 1).min(100) as u8);
    let exp = if (lo..hi).contains(&s.exp) {
        s.exp
    } else {
        notes.push(format!(
            "exp {} outside Lv {} ({lo}..{hi}): {lo}",
            s.exp, s.level
        ));
        lo
    };
    // The game's numbers win (the rebuilt ones only serve later level-ups).
    mon.stat = s.stats;
    mon.max_hp = s.max_hp;
    mon.hp = s.hp;
    mon.status = status_from_bits(s.status);
    mon.moves = s.moves.iter().map(|(m, _)| dex.move_id(m)).collect();
    mon.pp = s.moves.iter().map(|(_, p)| *p as i32).collect();
    mon.persim = s.held == "ITEM_PERSIM_BERRY";
    let (foes, ai, heals) = trainer_party(dex, trainer);
    let pots = |b: &[(String, u32)]| {
        b.iter()
            .filter(|(i, _)| i == "ITEM_POTION" || i == "ITEM_SUPER_POTION")
            .map(|x| x.1)
            .sum::<u32>()
    };
    let out = (0..n)
        .map(|k| {
            let mut rng = Rng::new(seed, k, 0xF1D0);
            let game = GameRng::from_u32(rng.next_u64() as u32);
            let mut st = St {
                dex,
                e: Engine::new(pb, dex),
                ctx,
                rng,
                game,
                c: Carry {
                    mon: mon.clone(),
                    exp,
                    ivs: s.ivs,
                    evs: s.evs,
                    nature: s.nature,
                },
                bag: s.bag.clone(),
                owned: s.owned.clone(),
                lost: vec![],
                clock: s.timer,
                badges: s.badges,
                starter: StarterObs {
                    nature: frlg_mon::stats::NATURE_NAMES[s.nature as usize].to_string(),
                    ivs: s.ivs,
                },
                wild: 0,
                turns: 0,
                hunt_s: 0.0,
                hunt_checks: 0,
                wild_seed: 0,
                wild_idx: 0,
                wild_state: 0,
                trace: false,
                fights: vec![],
            };
            let mut mem = BattleMem::default();
            let before = pots(&st.bag);
            let r = play_fight(
                &mut st,
                sec,
                Some(trainer),
                &foes,
                ai,
                heals,
                None,
                &mut mem,
                None,
            );
            FightOut {
                won: r.won && st.c.mon.hp > 0,
                turns: r.turns,
                hp: st.c.mon.hp.max(0),
                max_hp: st.c.mon.max_hp,
                potions: before - pots(&st.bag),
            }
        })
        .collect();
    (out, notes)
}

/// The fidelity check's wild lines: replay a played wild battle (`species` at `level`, met in section
/// `section`) `n` times from the played starting state, the foe's IVs drawn as the game draws them.
#[allow(clippy::too_many_arguments)]
pub fn replay_wild(
    pb: &Playbook,
    dex: &Dex,
    ctx: &crate::sim::Ctx,
    cal: &Calib,
    s: &StartState,
    species: &str,
    level: u32,
    section: &str,
    n: u64,
    seed: u64,
) -> Vec<(FightOut, WildOut)> {
    let Some(sec) = pb.sections.iter().find(|x| x.id == section) else {
        return vec![];
    };
    if !dex.has_species(species) || !dex.has_species(&s.species) {
        return vec![];
    }
    let sp = dex.id(&s.species);
    let mut mon = battle::make_mon(dex, sp, s.level, s.ivs, s.evs, s.nature, s.badges);
    mon.stat = s.stats;
    mon.max_hp = s.max_hp;
    mon.hp = s.hp;
    mon.status = status_from_bits(s.status);
    mon.moves = s.moves.iter().map(|(m, _)| dex.move_id(m)).collect();
    mon.pp = s.moves.iter().map(|(_, p)| *p as i32).collect();
    let growth = frlg_mon::stats::Growth::MediumSlow;
    let exp = s
        .exp
        .max(frlg_mon::stats::exp_for_level(growth, s.level as u8));
    let foe = dex.id(species);
    let pots = |b: &[(String, u32)]| {
        b.iter()
            .filter(|(i, _)| i == "ITEM_POTION" || i == "ITEM_SUPER_POTION")
            .map(|x| x.1)
            .sum::<u32>()
    };
    (0..n)
        .map(|k| {
            let mut rng = Rng::new(seed, k, 0xF1D1);
            let game = GameRng::from_u32(rng.next_u64() as u32);
            let mut st = St {
                dex,
                e: Engine::new(pb, dex),
                ctx,
                rng,
                game,
                c: Carry {
                    mon: mon.clone(),
                    exp,
                    ivs: s.ivs,
                    evs: s.evs,
                    nature: s.nature,
                },
                bag: s.bag.clone(),
                owned: s.owned.clone(),
                lost: vec![],
                clock: s.timer,
                badges: s.badges,
                starter: StarterObs {
                    nature: frlg_mon::stats::NATURE_NAMES[s.nature as usize].to_string(),
                    ivs: s.ivs,
                },
                wild: 0,
                turns: 0,
                hunt_s: 0.0,
                hunt_checks: 0,
                wild_seed: 0,
                wild_idx: 0,
                wild_state: 0,
                trace: false,
                fights: vec![],
            };
            let before = pots(&st.bag);
            let r = wild_fight(&mut st, sec, foe, level, cal);
            let w = r.as_ref().copied().unwrap_or_default();
            (
                FightOut {
                    won: r.is_ok(),
                    turns: st.turns,
                    hp: st.c.mon.hp.max(0),
                    max_hp: st.c.mon.max_hp,
                    potions: before - pots(&st.bag),
                },
                w,
            )
        })
        .collect()
}

/// Coordinate descent on the playbook's parameters. `spec` = `name:v1/v2/v3;name2:...` (candidate values
/// per parameter). Objective: (a) expected hours at `rung` when given (old model after Misty), else wall
/// seconds per Misty beaten. Common random numbers: every candidate uses the same seed. Two passes.
#[allow(clippy::too_many_arguments)]
pub fn optimise(
    pb: &mut Playbook,
    dex: &Dex,
    plan: &crate::eval::Plan,
    cal: &Calib,
    seed: u64,
    n: u64,
    spec: &str,
    rung: Option<&str>,
    by_b: bool,
) {
    let old = rung.map(|r| {
        let (trajs, _) = super::compose::old_trajs(plan, seed ^ 0xA5A5, 20_000);
        let (thr, target) = super::compose::thresholds(plan, r);
        (trajs, thr, target)
    });
    let score = |pb: &Playbook| -> (f64, String) {
        let res = run_many(pb, dex, plan, cal, seed, n);
        let s = summarize(&res);
        let per_misty = s.wall_s / s.done.max(1) as f64;
        match &old {
            Some((trajs, thr, target)) => {
                let e = super::compose::eht_exact(&res, trajs, thr, *target);
                (
                    if by_b { per_misty } else { e.hours },
                    format!(
                        "EHT {:.1} h, {per_misty:.0} s per Misty, Misty {:.1} % p50 {:.0} s, deaths {:.1} %",
                        e.hours,
                        100.0 * s.done as f64 / s.n as f64,
                        s.pct(0.5),
                        100.0 * s.deaths as f64 / s.n as f64
                    ),
                )
            }
            None => (
                per_misty,
                format!(
                    "{per_misty:.0} s per Misty, Misty {:.1} % p50 {:.0} s",
                    100.0 * s.done as f64 / s.n as f64,
                    s.pct(0.5)
                ),
            ),
        }
    };
    let axes: Vec<(String, Vec<f64>)> = spec
        .split(';')
        .filter(|a| !a.is_empty())
        .map(|a| {
            let (k, vs) = a.split_once(':').expect("name:v1/v2");
            assert!(pb.params.contains_key(k), "unknown param {k}");
            (
                k.to_string(),
                vs.split('/').map(|v| v.parse().unwrap()).collect(),
            )
        })
        .collect();
    let (mut best, d) = score(pb);
    println!("start: {d}");
    for pass in 0..2 {
        for (k, vs) in &axes {
            let start = pb.params[k];
            let mut keep = start;
            for &v in vs {
                if v == start {
                    continue;
                }
                pb.params.insert(k.clone(), v);
                let (sc, d) = score(pb);
                println!("pass {pass} {k}={v}: {d}");
                if sc < best {
                    best = sc;
                    keep = v;
                    println!("  -> keep {k}={v}");
                }
                pb.params.insert(k.clone(), keep);
            }
        }
    }
    println!(
        "best: {}",
        pb.params
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(",")
    );
}

/// `frlg-human pbsim [--playbook p.json] [--calib c.json] [--plan plan.md] [--n N] [--seed S] [--trace k]
/// [--fights]`.
pub fn cli(args: &[String], dex: &'static Dex) {
    let flag = |n: &str| {
        args.iter()
            .position(|a| a == n)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let pb_path = flag("--playbook").unwrap_or(super::PLAYBOOK_JSON.into());
    let cal_path = flag("--calib").unwrap_or(CALIB_JSON.into());
    let plan_path = flag("--plan").unwrap_or("human-run/plans/2013-death-resets.md".into());
    let n: u64 = flag("--n").map_or(10_000, |v| v.parse().unwrap());
    let seed: u64 = flag("--seed").map_or(1, |v| v.parse().unwrap());
    let mut pb =
        super::parse(&std::fs::read_to_string(&pb_path).expect("playbook")).expect("playbook");
    // `--set name=value[,name=value]`: parameter overrides (the optimiser's probes).
    if let Some(sets) = flag("--set") {
        for kv in sets.split(',') {
            let (k, v) = kv.split_once('=').expect("--set name=value");
            assert!(pb.params.contains_key(k), "unknown param {k}");
            pb.params.insert(k.to_string(), v.parse().expect("number"));
        }
    }
    let bad = super::validate(&pb, dex);
    assert!(bad.is_empty(), "unknown names {bad:?}");
    let cal: Calib =
        serde_json::from_str(&std::fs::read_to_string(&cal_path).expect("calib")).expect("calib");
    let plan = crate::eval::Plan::load(dex, &std::fs::read_to_string(&plan_path).expect("plan"))
        .expect("plan");
    if let Some(k) = flag("--trace") {
        let ctx = plan.ctx();
        let r = attempt(&pb, dex, &ctx, &cal, seed, k.parse().unwrap(), true);
        println!(
            "{:?} at {:.0}s (off {:.0}s), wild {}, turns {}",
            r.end, r.timer_s, r.off_s, r.wild, r.turns
        );
        return;
    }
    if let Some(spec) = flag("--opt") {
        optimise(
            &mut pb,
            dex,
            &plan,
            &cal,
            seed,
            n,
            &spec,
            flag("--rung").as_deref(),
            // `--by-b`: descend on (b) while printing (a) too (needs `--rung`).
            args.iter().any(|a| a == "--by-b"),
        );
        return;
    }
    let res = run_many(&pb, dex, &plan, &cal, seed, n);
    let sum = summarize(&res);
    print!("{}", sum.text());
    // `--sections-out <file>`: the section medians for the review video's splits.
    if let Some(path) = flag("--sections-out") {
        super::sim_sections::write(&path, &pb, &sum);
    }
    if args.iter().any(|a| a == "--fights") {
        print!("{}", fights_text(&res));
    }
    // (a): the old model after Misty, at a rung of its reset table.
    if let Some(rung) = flag("--rung") {
        let m: u64 = flag("--old-n").map_or(20_000, |v| v.parse().unwrap());
        let (trajs, tried) = super::compose::old_trajs(&plan, seed ^ 0xA5A5, m);
        let (thr, target) = super::compose::thresholds(&plan, &rung);
        let e = super::compose::eht_exact(&res, &trajs, &thr, target);
        let fin = trajs.iter().filter(|t| t.finished).count();
        println!(
            "(a) at {rung}: EHT {:.1} h ({} successes in {} paired attempts; after Misty {} resets, {} deaths); \
             old trajectories past misty-badge {} of {tried}, {fin} finish",
            e.hours,
            e.successes,
            e.attempts,
            e.post_resets,
            e.post_deaths,
            trajs.len()
        );
        // `--exchange`: the price of a second at Misty against a point of death, under each
        // objective, at this rung and its neighbours.
        if args.iter().any(|a| a == "--exchange") {
            let mut rungs = vec![rung.clone()];
            for r in ["WR+10m", "WR+20m", "WR+40m"] {
                if !rungs.iter().any(|x| x == r) {
                    rungs.push(r.to_string());
                }
            }
            for r in rungs {
                let (thr, target) = super::compose::thresholds(&plan, &r);
                let x = super::compose::exchange(&res, &trajs, &thr, target, 10.0);
                let (sb, sa) = x.s_per_pp();
                println!(
                    "exchange at {r}: (b) {:.0} s per Misty, {:+.2} s per s at Misty, {:+.1} s per pp death \
                     -> 1 pp = {sb:.1} s; (a) {:.1} h, {:+.3} % per s, {:+.2} % per pp death -> 1 pp = {sa:.1} s",
                    x.b, x.b_per_s, x.b_per_pp, x.a_h, x.a_pct_per_s, x.a_pct_per_pp
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fitted rule's dead-ID rate and earliest-target offset (`main97-tid-starter.md` 4: 4.6 %,
    /// median offset 783) on every 16th TID.
    #[test]
    fn tid_targets_match_the_doc() {
        let t = super::super::schema::StarterTarget {
            natures: vec!["Rash".into(), "Mild".into()],
            min_iv: [5, 8, 5, 22, 30, 0],
            source: String::new(),
            frame_lo: 8110,
            frame_hi: 11807,
        };
        let mut dead = 0;
        let mut offs = vec![];
        for tid in (0..65536u32).step_by(16) {
            match tid_target(tid, &t) {
                None => dead += 1,
                Some((f, _, _)) => offs.push(f - 8110),
            }
        }
        offs.sort();
        let dead_p = dead as f64 / 4096.0;
        let med = offs[offs.len() / 2];
        assert!((0.03..0.065).contains(&dead_p), "dead {dead_p}");
        assert!((700..870).contains(&med), "median {med}");
    }

    /// The sections past Misty (`playbook/EXTEND.md`) are outside the simulator: the committed
    /// playbook simulates exactly as its power-on-to-Misty base `p7-misty.json` does.
    #[test]
    fn sections_past_misty_are_not_simulated() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
        let dex: &'static Dex = Box::leak(Box::new(Dex::load()));
        let full = super::super::parse(&read(super::super::PLAYBOOK_JSON)).unwrap();
        let base = super::super::parse(&read("human-run/playbook/p7-misty.json")).unwrap();
        let cal: Calib = serde_json::from_str(&read(CALIB_JSON)).unwrap();
        assert_eq!(sim_scope(&full, &cal), base.sections.len());
        assert_eq!(full.sections[..base.sections.len()], base.sections[..]);
        let plan =
            crate::eval::Plan::load(dex, &read("human-run/plans/2013-death-resets.md")).unwrap();
        let ctx = plan.ctx();
        for k in 0..40 {
            let a = attempt(&full, dex, &ctx, &cal, 7, k, false);
            let b = attempt(&base, dex, &ctx, &cal, 7, k, false);
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "attempt {k}");
        }
    }
}
