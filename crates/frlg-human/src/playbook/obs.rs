//! The observation layer: everything the playbook may read, and nothing else. Both executors build
//! an [`Obs`] (the emulator from RAM, the simulator from its state) and hand only that to the engine.
//!
//! Visible to a human, so included:
//! - our party: exact HP, PP, status, stats, level (the HP box and the summary screen);
//! - the foe's species, level and status (the name box) and its HP bar as a colour plus an eyeballed
//!   fraction in 10 % steps ([`BattleObs::foe_bar`]);
//! - who moved first, the foe's move name, crits, misses, super / not very effective (battle text);
//! - bag counts, money, the Pokédex owned flags;
//! - the run timer; the starter's IVs and nature (known from the reset); the trainer ID.
//!
//! Not visible, so absent: RNG state, damage rolls, the foe's exact HP, the AI's choice, anything
//! about the future.

/// `B_HEALTHBAR_NUM_PIXELS` (`decompiled/src/battle_interface.c:1844`): the bar is 48 pixels.
pub const BAR_PX: u32 = 48;

/// The HP bar in pixels, as the game draws it: `GetScaledHPFraction(hp, maxhp, 48)`, at least 1 pixel
/// while the mon is alive (`decompiled/src/battle_interface.c:2155-2163`).
pub fn bar_px(hp: i32, max_hp: i32) -> u32 {
    if hp <= 0 || max_hp <= 0 {
        return 0;
    }
    let r = (hp as i64 * BAR_PX as i64 / max_hp as i64) as u32;
    r.max(1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarColor {
    Green,
    Yellow,
    Red,
    Empty,
}

/// `GetHPBarLevel` (`decompiled/src/battle_interface.c:2165-2185`): green above 24 px, yellow above 9,
/// red from 1. A full bar is green.
pub fn bar_color(px: u32) -> BarColor {
    if px > BAR_PX * 50 / 100 {
        BarColor::Green
    } else if px > BAR_PX * 20 / 100 {
        BarColor::Yellow
    } else if px > 0 {
        BarColor::Red
    } else {
        BarColor::Empty
    }
}

impl BarColor {
    pub fn name(self) -> &'static str {
        match self {
            BarColor::Green => "green",
            BarColor::Yellow => "yellow",
            BarColor::Red => "red",
            BarColor::Empty => "empty",
        }
    }
}

/// One of our party members as the summary screen shows it.
#[derive(Clone, Debug, Default)]
pub struct MonObs {
    pub species: String,
    pub level: u32,
    pub hp: i32,
    pub max_hp: i32,
    /// `none`, `poison`, `burn`, `paralysis`, `sleep`, `freeze`.
    pub status: String,
    /// Atk, Def, Spe, SpA, SpD as displayed.
    pub stats: [i32; 5],
    /// Move names with PP left.
    pub moves: Vec<(String, u32)>,
}

/// What the last turn showed (the battle text). Tier 1 reads the flags from battle RAM while the turn
/// plays (`play/battle_turn.rs`), the simulator from its own battle engine (`battle::TurnFacts`).
#[derive(Clone, Debug, Default)]
pub struct TurnObs {
    /// Our move came before the foe's ("SQUIRTLE used ..." first; the foe's move after it or not at
    /// all). False after an item, a switch or a run.
    pub moved_first: bool,
    pub my_move: Option<String>,
    pub foe_move: Option<String>,
    /// "A critical hit!" after our move / after the foe's.
    pub crit_dealt: bool,
    pub crit_taken: bool,
    /// "<mon>'s attack missed!" for our move / the foe's.
    pub missed: bool,
    pub foe_missed: bool,
    /// "It's super effective!" / "It's not very effective…" after our move.
    pub super_effective: bool,
    pub not_very_effective: bool,
    /// The same after the foe's move.
    pub foe_super_effective: bool,
    pub foe_not_very_effective: bool,
}

impl TurnObs {
    /// The crit, miss, effectiveness and order lines of a turn (side 0 = us, 1 = the foe).
    pub fn with_facts(mut self, f: &crate::battle::TurnFacts) -> Self {
        self.moved_first = f.moved_first();
        self.crit_dealt = f.crit[0];
        self.crit_taken = f.crit[1];
        self.missed = f.missed[0];
        self.foe_missed = f.missed[1];
        self.super_effective = f.super_eff[0];
        self.not_very_effective = f.not_very[0];
        self.foe_super_effective = f.super_eff[1];
        self.foe_not_very_effective = f.not_very[1];
        self
    }
}

#[derive(Clone, Debug, Default)]
pub struct BattleObs {
    /// `TRAINER_*`, `None` for a wild battle.
    pub trainer: Option<String>,
    pub foe_species: String,
    pub foe_level: u32,
    pub foe_status: String,
    /// The bar in pixels (0..=48). Rules read [`BattleObs::foe_bar`] and [`BattleObs::foe_color`].
    pub foe_bar_px: u32,
    /// Turns this foe mon has been on the field before this choice (0 on its first turn).
    pub foe_turns: u32,
    /// Our action menus answered in this battle before this one.
    pub turn: u32,
    /// Our party slot on the field.
    pub active: usize,
    pub last: Option<TurnObs>,
    pub balls_thrown: u32,
    /// Our active mon's stat stages, Atk, Def, Spe, SpA, SpD, Acc, Eva (-6..=6, 0 = neutral): the human
    /// counts the battle text ("BLASTOISE's SP. ATK rose!", "... fell!"). The League rules stack X items
    /// up to a stage.
    pub stages: [i8; 7],
    /// The foe's stat stages, same order: the battle text says them too ("KINGDRA's ATTACK rose!").
    pub foe_stages: [i8; 7],
}

impl BattleObs {
    /// The eyeballed fraction: the bar read to the nearest 10 %.
    pub fn foe_bar(&self) -> f64 {
        (self.foe_bar_px as f64 / BAR_PX as f64 * 10.0).round() / 10.0
    }

    pub fn foe_color(&self) -> BarColor {
        bar_color(self.foe_bar_px)
    }
}

/// The starter as the reset screen showed it.
#[derive(Clone, Debug, Default)]
pub struct StarterObs {
    pub nature: String,
    /// HP, Atk, Def, Spe, SpA, SpD.
    pub ivs: [u32; 6],
}

/// The whole human view at one decision.
#[derive(Clone, Debug, Default)]
pub struct Obs {
    /// Seconds since New Game.
    pub timer_s: f64,
    pub tid: Option<u16>,
    pub starter: StarterObs,
    pub party: Vec<MonObs>,
    pub bag: Vec<(String, u32)>,
    pub money: u32,
    /// Species owned (Pokédex flags).
    pub owned: Vec<String>,
    /// Trainers lost to without a blackout (the lab rival, `battle_setup.c:905-915`).
    pub lost: Vec<String>,
    pub battle: Option<BattleObs>,
}

impl Obs {
    /// The mon the rules talk about: the active battler in battle, else the lead.
    pub fn me(&self) -> Option<&MonObs> {
        let i = self.battle.as_ref().map_or(0, |b| b.active);
        self.party.get(i).or(self.party.first())
    }

    pub fn have(&self, item: &str) -> u32 {
        self.bag
            .iter()
            .filter(|(n, _)| n == item)
            .map(|(_, c)| *c)
            .sum()
    }

    pub fn owns(&self, species: &str) -> bool {
        self.owned.iter().any(|s| s == species)
    }
}

/// `STATUS1_*` (`decompiled/include/constants/battle.h`) as the status names rules use.
pub fn status_name(s: crate::battle::Status1) -> &'static str {
    use crate::battle::Status1;
    match s {
        Status1::None => "none",
        Status1::Poison | Status1::Toxic(_) => "poison",
        Status1::Burn => "burn",
        Status1::Paralysis => "paralysis",
        Status1::Sleep(_) => "sleep",
        Status1::Freeze => "freeze",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_matches_the_game() {
        // 1 HP of 40 is still one pixel; full is 48.
        assert_eq!(bar_px(1, 40), 1);
        assert_eq!(bar_px(40, 40), 48);
        assert_eq!(bar_px(0, 40), 0);
        // 20 % of 48 is 9.6 -> red at <= 9 px, yellow from 10 px.
        assert_eq!(bar_color(9), BarColor::Red);
        assert_eq!(bar_color(10), BarColor::Yellow);
        assert_eq!(bar_color(24), BarColor::Yellow);
        assert_eq!(bar_color(25), BarColor::Green);
        let b = BattleObs {
            foe_bar_px: 26,
            ..Default::default()
        };
        assert_eq!(b.foe_bar(), 0.5);
    }
}
