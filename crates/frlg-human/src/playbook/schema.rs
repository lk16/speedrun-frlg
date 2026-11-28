//! `human-run/playbook/playbook.json`: the serde types. Data only; [`super::engine`] evaluates it.
//!
//! Names are the decomp's constants (`SPECIES_SPEAROW`, `MOVE_BUBBLE`, `ITEM_POTION`,
//! `TRAINER_LEADER_BROCK`, `MAP_ROUTE3`), so every name is checkable against `human-run/data/dex.json`
//! (a test does it). Numbers that the optimiser tunes are written as `{"param": "name"}` and live in
//! [`Playbook::params`].
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Playbook {
    pub name: String,
    /// `"LG"` or `"FR"`.
    pub version: String,
    pub starter: String,
    pub setup: Setup,
    /// Tunable numbers, referenced from rules as `{"param": "<name>"}`.
    #[serde(default)]
    pub params: BTreeMap<String, f64>,
    pub sections: Vec<Section>,
    /// Free text kept at the top of the rendered document (assumptions, sources).
    #[serde(default)]
    pub notes: Vec<String>,
}

/// What the human sets up before the run, and the manips. Rendered as the first section.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Setup {
    /// The options save on the cartridge (carried into New Game, `new_game.c:107+`,
    /// `title_screen.c:739-741`).
    pub options: OptionsSave,
    /// The title A press, seconds after the first frame of the title fade-in.
    pub title_press_s: f64,
    /// The hardware wild-encounter seed a hit gives (`sWildEncounterData.rngState`).
    pub wild_seed: u32,
    pub starter: StarterTarget,
    #[serde(default)]
    pub notes: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OptionsSave {
    pub text: String,
    pub scene: String,
    pub style: String,
    pub button_mode: String,
    pub sound: String,
}

/// The starter the reset keeps. IV minima are `[hp, atk, def, spe, spa, spd]`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StarterTarget {
    pub natures: Vec<String>,
    pub min_iv: [u32; 6],
    /// Where the target comes from (the TID check, or the starter-manip model meanwhile).
    pub source: String,
    /// The TID check (`video-analysis/main97-tid-starter.md`): take the earliest FRAME (the n-th
    /// `Random()` after the ID seeds `gRngValue`) at or after `frame_lo` meeting the target; reset at the
    /// trainer card when there is none by `frame_hi` (a dead ID). 0/0 = no window (the old model).
    #[serde(default)]
    pub frame_lo: u32,
    #[serde(default)]
    pub frame_hi: u32,
}

/// One stretch of the route, from the previous section's end to `until`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub title: String,
    /// The checkpoint that ends the section (the controller's stage name, which the simulator uses too).
    pub until: String,
    /// The maps whose wild table is rendered and whose encounters the rules below answer.
    #[serde(default)]
    pub sites: Vec<String>,
    /// One action per species; the first matching rule wins. Species with no rule are run from.
    #[serde(default)]
    pub encounters: Vec<EncRule>,
    /// Trainers in route order.
    #[serde(default)]
    pub trainers: Vec<TrainerPlan>,
    /// Stand in the grass for a species not caught yet (the Spearow catch).
    #[serde(default)]
    pub hunts: Vec<Hunt>,
    /// Field item use at the section's end (and before each trainer of the section, with
    /// [`TrainerPlan::pre`]): the first matching rule is applied until none matches.
    #[serde(default)]
    pub field: Vec<Rule>,
    /// Checked at the section's end; the first matching rule resets the attempt.
    #[serde(default)]
    pub resets: Vec<ResetRule>,
    #[serde(default)]
    pub target_hp: Option<HpTarget>,
    /// Route choices of the section, taken when their condition holds (e.g. a Pokémon Center visit).
    #[serde(default)]
    pub branches: Vec<Branch>,
    /// Mart stops whose shopping list the playbook sets (an override of the controller's list at that
    /// stage and mart, `play/shop.rs` `mart_topup`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shops: Vec<Shop>,
    /// What the controller does on the way (moves learned and forgotten, TMs and HMs, evolutions,
    /// trades, PC deposits): rendered for the human, never executed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub logistics: Vec<String>,
    /// Base case past Misty (`playbook/EXTEND.md`): a trainer the section does not list, and a wild
    /// species no encounter rule matches, are played by the old controller's policy (logged as such),
    /// instead of the engine's fallback (repeat the last move; run).
    #[serde(default, skip_serializing_if = "is_false")]
    pub controller_fallback: bool,
    #[serde(default)]
    pub notes: Vec<String>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// One mart stop: at the end of the shopping the bag holds at least `buy`'s counts (`[item, n]`, a
/// top-up as the controller's lists are); every one of `sell`'s items is sold first.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Shop {
    /// The controller stage whose mart stop this is.
    pub at: String,
    /// `MAP_*` of the mart.
    pub mart: String,
    #[serde(default)]
    pub buy: Vec<(String, u32)>,
    #[serde(default)]
    pub sell: Vec<String>,
    #[serde(default)]
    pub note: String,
}

/// A named route choice the executors know (`mt-moon-center`: heal at the Route 4 Center).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Branch {
    pub name: String,
    pub when: Cond,
    #[serde(default)]
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EncRule {
    /// `SPECIES_*`, or `"*"` for every species.
    pub species: String,
    #[serde(default)]
    pub when: Cond,
    pub act: EncAct,
    #[serde(default)]
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum EncAct {
    Run,
    /// Knock it out for exp with these rules (default: the first damaging move, repeated).
    Fight {
        #[serde(default)]
        rules: Vec<Rule>,
    },
    /// Catch it if no member of its species is owned yet; else run.
    Catch(CatchPlan),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CatchPlan {
    pub ball: String,
    /// Balls thrown at one encounter before running.
    pub max_balls: Num,
    /// Weaken with this move while the foe's bar is above `throw_below`.
    #[serde(default)]
    pub weaken: Option<String>,
    /// The eyeballed foe HP fraction at or below which the ball is thrown.
    #[serde(default = "one")]
    pub throw_below: Num,
    /// Checked first at every menu (a Potion when our HP is low); first match wins.
    #[serde(default)]
    pub rules: Vec<Rule>,
}

fn one() -> Num {
    Num::Lit(1.0)
}

/// A trainer fight. `optional` fights carry a `fight_if` condition (default: fight).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TrainerPlan {
    pub trainer: String,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub fight_if: Option<Cond>,
    /// The carry's expected level here, for the damage facts of the rendered document.
    #[serde(default)]
    pub level: Option<u32>,
    /// Render the rules as a decision tree (hard fights) rather than one line per foe.
    #[serde(default)]
    pub tree: bool,
    /// The damage facts assume Torrent (the plan enters this fight at <= 1/3 HP).
    #[serde(default)]
    pub torrent: bool,
    /// Field rules right before the fight (heals that set the entry HP).
    #[serde(default)]
    pub pre: Vec<Rule>,
    /// Per foe species; a foe with no plan uses `default`.
    pub mons: Vec<MonPlan>,
    #[serde(default)]
    pub default: Vec<Rule>,
    #[serde(default)]
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MonPlan {
    pub species: String,
    pub rules: Vec<Rule>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Hunt {
    /// The controller stage after which the hunt runs (on the hunt's map or next to it).
    pub after: String,
    pub site: String,
    pub species: Vec<String>,
    #[serde(default)]
    pub when: Cond,
    /// Give up after this many seconds of walking in the grass (battles not counted).
    pub max_s: Num,
    /// Walk the whole budget even after the species are owned (an exp grind; the species list may be
    /// empty).
    #[serde(default)]
    pub full: bool,
    /// Field rules right before the hunt (a Potion so that the weakening turns are safe).
    #[serde(default)]
    pub pre: Vec<Rule>,
    #[serde(default)]
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ResetRule {
    pub when: Cond,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HpTarget {
    #[serde(default)]
    pub min: Option<Num>,
    #[serde(default)]
    pub max: Option<Num>,
    #[serde(default)]
    pub note: String,
}

/// "if `when` then `then`".
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    #[serde(default)]
    pub when: Cond,
    pub then: Act,
    #[serde(default)]
    pub note: String,
}

/// What the human does. Battle actions apply in battle; `item` also in the field.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Act {
    /// `MOVE_*`.
    Move(String),
    /// `ITEM_*` on the active mon (in the field: on party slot 0).
    Item(String),
    /// A Poké Ball (`ITEM_*_BALL`).
    Ball(String),
    /// Switch to party slot n.
    Switch(u32),
    /// Switch to the first party mon of this species (`SPECIES_*`) that is not on the field and not
    /// fainted (POKEMON, the mon, SHIFT). The foe gets its move in first (a switch has priority).
    SwitchTo(String),
    Run,
    /// The last move used in this battle again (the fallback when a planned KO fails).
    Repeat,
    Reset(String),
    /// Field only: a poisoned lead walks until its HP is at most n (1 HP per 4 steps,
    /// `decompiled/src/field_poison.c`), the Torrent entry of a steered fight.
    PoisonWalk(Num),
}

/// A number: a literal, or a named parameter of [`Playbook::params`].
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Num {
    Lit(f64),
    Param { param: String },
}

/// A condition on the [`super::obs::Obs`] (and nothing else).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Cond {
    #[default]
    Always,
    All(Vec<Cond>),
    Any(Vec<Cond>),
    Not(Box<Cond>),
    /// Our active mon's exact HP.
    HpLe(Num),
    HpGe(Num),
    /// HP / max HP.
    HpFracLe(Num),
    HpFracGe(Num),
    /// HP <= max / 3 (Blaze / Torrent / Overgrow, `pokemon.c` `CalculateBaseDamage`).
    Torrent,
    /// `none`, `poison`, `burn`, `paralysis`, `sleep`, `freeze`.
    Status(String),
    /// The eyeballed foe HP fraction (10 % steps).
    FoeBarLe(Num),
    FoeBarGt(Num),
    /// `green`, `yellow`, `red` (`battle_interface.c:2165-2185`).
    FoeColor(String),
    FoeStatus(String),
    FoeLevelGe(u32),
    /// Turns this foe mon has been on the field (the human counts them).
    FoeTurnGe(u32),
    /// This foe mon has been out fewer than n turns (its first n turns; a parameter, so the
    /// optimiser can set how many openers a rule plays).
    FoeTurnLt(Num),
    /// The foe used this move last turn (the battle text says so).
    FoeUsed(String),
    /// Last turn: we moved first (our move came before the foe's, or the foe did not move).
    MovedFirst,
    /// Last turn's battle text: "A critical hit!" after the foe's move / after ours.
    CritTaken,
    CritDealt,
    /// Last turn: our move missed / the foe's did ("<mon>'s attack missed!").
    Missed,
    FoeMissed,
    /// Last turn: "It's super effective!" / "It's not very effective…" after our move.
    SuperEffective,
    NotVeryEffective,
    /// The same after the foe's move.
    FoeSuperEffective,
    FoeNotVeryEffective,
    /// Bag count of an item.
    HaveGe {
        item: String,
        n: u32,
    },
    /// A species is owned (Pokédex).
    Owned(String),
    /// The run timer, seconds since New Game.
    TimerGe(Num),
    TimerLe(Num),
    LevelGe(Num),
    LevelLe(Num),
    /// The active mon's stat (summary screen): `atk`, `def`, `spe`, `spa`, `spd`.
    StatGe {
        stat: String,
        v: Num,
    },
    /// The starter's IVs (known from the reset): `hp`, `atk`, `def`, `spe`, `spa`, `spd`.
    IvGe {
        stat: String,
        v: Num,
    },
    Nature(Vec<String>),
    /// Our active mon's stat stage in this battle (`atk`, `def`, `spe`, `spa`, `spd`, `acc`, `eva`;
    /// 0 = neutral, -6..=6), counted from the battle text.
    StageGe {
        stat: String,
        n: i32,
    },
    StageLe {
        stat: String,
        n: i32,
    },
    /// The foe's stat stage (same names), counted from the battle text ("KINGDRA's ATTACK rose!").
    FoeStageGe {
        stat: String,
        n: i32,
    },
    /// PP left of one of our moves.
    PpLe {
        mv: String,
        n: u32,
    },
    /// A party mon of this species (`SPECIES_*`) other than the active one has HP left (the party
    /// screen shows it).
    PartyAlive(String),
    /// This battle's foe is from this trainer.
    Trainer(String),
    /// We lost to this trainer and the game went on (only the lab rival can do that: an early-rival
    /// battle heals after a loss, `decompiled/src/battle_setup.c:905-915`). The human saw the loss.
    Lost(String),
}
