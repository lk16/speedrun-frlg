//! Plan parameters: the machine-readable block of a `human-run/plans/NNN-*.md` file.

use serde::Deserialize;

/// One execution-loss event (`Params::slow`).
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct SlowEvent {
    /// Segment name; a trailing `*` matches every segment with that prefix.
    pub seg: String,
    pub p: f64,
    /// Mean of the exponential cost, seconds.
    pub mean_s: f64,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Hunt {
    /// Segment name this hunt is inserted after.
    pub after: String,
    pub site: String,
    /// `land`, `water` or `fish`.
    pub area: String,
    /// Step budget (fishing: casts).
    pub steps: u32,
    /// Species the human leaves alone even if new (too rare to be worth the steps).
    pub skip: Vec<String>,
    /// Frames to get to the hunting spot and back (walking out of the way), run speed.
    pub detour_tiles: u32,
    /// The hunting spot is on the route (the WR order catches in the Safari Zone, the Power Plant,
    /// the Mansion on the way): `detour_tiles` is the whole extra walk (the Fly-point table is not
    /// used) and a Safari entry is already paid by the route's own fee segment.
    pub on_route: bool,
    /// Leave after this many new species were caught on this visit (0 = stay until the site is
    /// complete or the step budget is spent).
    pub stop_after: u32,
    /// Lead-level Repel (0 = none): the first healthy party mon is a Lv N mon and a Repel is
    /// active, so land encounters below N never start (`wild_encounter.c:601`).
    pub repel_level: u32,
}

impl Default for Hunt {
    fn default() -> Self {
        Hunt {
            after: String::new(),
            site: String::new(),
            area: "land".into(),
            steps: 200,
            skip: vec![],
            detour_tiles: 0,
            on_route: false,
            stop_after: 0,
            repel_level: 0,
        }
    }
}

/// Wild fights for exp at a fixed point of the route.
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Grind {
    pub after: String,
    pub battles: u32,
    pub level: u32,
    pub yield_: u32,
}

impl Default for Grind {
    fn default() -> Self {
        Grind {
            after: String::new(),
            battles: 5,
            level: 20,
            yield_: 70,
        }
    }
}

/// A gift mon or a one-off wild battle (`givemon` / `setwildbattle` in the decomp scripts).
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Special {
    pub after: String,
    /// `gift`, `trade`, `buy` or `static`.
    pub kind: String,
    pub species: Vec<String>,
    pub level: u32,
    /// Frames for the whole event (walking out of the way, cutscene, menus), before text_factor.
    pub frames: u32,
    /// Static catches: wear it down to this HP fraction first.
    pub hp_frac: f64,
    pub ball: String,
    pub max_throws: u32,
    /// Species that must already be caught or the event is skipped for free (in-game trades).
    pub requires: Vec<String>,
    /// `buy` events (Celadon Game Corner prizes): money paid, at 20 per coin
    /// (`CeladonCity_GameCorner/scripts.inc:38-61`); skipped when the money model is on and the
    /// money is not there, or when every species is already caught.
    pub cost: u32,
}

impl Default for Special {
    fn default() -> Self {
        Special {
            after: String::new(),
            kind: "gift".into(),
            species: vec![],
            level: 30,
            frames: 600,
            hp_frac: 0.2,
            ball: "ultra".into(),
            max_throws: 30,
            requires: vec![],
            cost: 0,
        }
    }
}

/// One evolution the human performs to bank a dex entry without a catch ("evos", the WR runner's
/// word). `species` is the evolved form obtained; its pre-evolution comes from the species table
/// (`decompiled/src/data/pokemon/evolution.h`) and must already be caught, else the event is skipped
/// for free. `via`:
///
/// * `stone`: the evolution item `item` (`MOON`, `LEAF`, `FIRE`, `THUNDER`, `WATER`). A stone that is
///   found costs nothing; `buy` pays the Celadon price (`CeladonCity_DepartmentStore_4F/scripts.inc:31-34`,
///   `items.json`, 2100) and the event is skipped when the money is not there.
/// * `candy`: Rare Candies from the stock the pickups fill: one candy per level the mon is short of its
///   evolution level, at least one (a mon caught above its level evolves on its next level-up).
/// * `level`: the pre-evolution takes part in a fight (lead swap) and levels past its evolution level:
///   frames only (a guess; the WR's bug chains, `wr-3.25.25-main97.md` 2:05-2:07).
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Evolve {
    pub after: String,
    pub species: String,
    pub via: String,
    pub item: String,
    pub buy: bool,
    /// Candies for `candy` (0 = derive from the catch level).
    pub candies: u32,
    /// Scene frames before `text_factor` (0 = the default of the kind).
    pub frames: u32,
}

impl Default for Evolve {
    fn default() -> Self {
        Evolve {
            after: String::new(),
            species: String::new(),
            via: "stone".into(),
            item: String::new(),
            buy: false,
            candies: 0,
            frames: 0,
        }
    }
}

/// A TM, HM or tutor move taught to the carry (or Mewtwo) after the named segment.
/// `frames` is the whole event before `text_factor` (walking to the tutor, menus);
/// `cost` is money when the TM is bought (TM28 Dig is also a free pickup in Cerulean,
/// `decompiled/data/maps/CeruleanCity/scripts.inc:179-187`; the Celadon mart sells it for
/// 2000, `CeladonCity_DepartmentStore_2F/scripts.inc:57`, `items.json`).
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Teach {
    pub after: String,
    pub mv: String,
    pub frames: u32,
    pub cost: u32,
    /// Teach Mewtwo instead of the carry (post-catch).
    pub mewtwo: bool,
    /// A Game Corner prize TM (`CeladonCity_GameCorner_PrizeRoom/scripts.inc`: TM13 / TM23 / TM24 / TM30 /
    /// TM35, 3500-4000 coins); `cost` is its price in money at 20 per coin. With `coin_case_frames` the
    /// Coin Case is needed (fetched here, once, like the Abra's) and the coins come in purchases of 50.
    pub prize: bool,
}

impl Default for Teach {
    fn default() -> Self {
        Teach {
            after: String::new(),
            mv: String::new(),
            frames: 800,
            cost: 0,
            mewtwo: false,
            prize: false,
        }
    }
}

/// An Elixir-class pickup after the named segment (`frames` covers the detour), used
/// between trainer fights when attacking PP runs low. On-route item balls, decomp-cited:
/// Elixir in Pokémon Mansion B1F and Silph Co 5F, Max Elixir + Max Ether on Route 23,
/// Max Elixir on Route 17 and in the Power Plant, Elixir + Ether on Route 25 (each map's
/// `map.json`).
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct ElixirPickup {
    pub after: String,
    /// "elixir" (10 PP per move), "max" (all PP), or "candy" (a Rare Candy, eaten just
    /// before the League: on-route balls in Cerulean City, Route 6/9/12/17 and
    /// Mansion 3F, each map's `map.json`).
    pub kind: String,
    pub frames: u32,
}

impl Default for ElixirPickup {
    fn default() -> Self {
        ElixirPickup {
            after: String::new(),
            kind: "elixir".into(),
            frames: 400,
        }
    }
}

/// Battle items bought after the named segment (Celadon Dept. 5F sells the X line,
/// `decompiled/data/maps/CeladonCity_DepartmentStore_5F/scripts.inc:29-35`; prices
/// `items.json`: X Attack 500, X Defend 550, X Speed 350, X Special 350, Dire Hit 650).
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct XBuy {
    pub after: String,
    pub attack: u32,
    pub defend: u32,
    pub speed: u32,
    pub special: u32,
    pub dire: u32,
    /// X Accuracy (950, `items.json`; the WR bag holds 2-3) and Guard Spec (700; the WR bag holds 2).
    pub accuracy: u32,
    pub guard: u32,
    /// Revives (1500 each, `items.json`): bring sacrificed teammates back between
    /// League fights.
    pub revives: u32,
    /// Hyper Potions for the League (1200 each, `items.json`; Saffron Mart sells them,
    /// `data/maps/SaffronCity_Mart/scripts.inc`); each is one heal use in a League fight.
    pub heals: u32,
    pub frames: u32,
}

/// Optional trainers the route fights beyond the cone-forced ones (the WR run buys experience: Josh
/// in Mt. Moon, the Route 3 bug catchers; `STRATEGY.md` 4): a fight segment inserted after `after`.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct ExtraFight {
    pub name: String,
    pub after: String,
    /// Event-script labels of the trainers (`decompiled/data/maps/*/scripts.inc`).
    pub scripts: Vec<String>,
}

/// A conditional skip (`Params::cond_skips`): when the attempt reaches one of `segs` and its clock at the
/// most recent WR split it has passed (`wrsplits::WR_SPLITS`) is more than `behind` seconds past the WR's
/// time at that split, the segments are not played (no frames, no catches, no items). The human's
/// emergency lever when behind pace (`STRATEGY.md` 5.3, "skip Plants and Pewter"; T09 4:53:31); a segment
/// name the route does not contain is ignored.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct CondSkip {
    pub segs: Vec<String>,
    pub behind: f64,
}

/// One window of the extended risk lane (`Params::risk_windows`): the lane fights after the previous
/// window's `until` segment, up to and including this one, use `power` as the carry's Atk/SpA factor
/// and `foe` for the foes' (0 = the global value). Fitted to the runner's windowed pass rate.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct RiskWindow {
    pub until: String,
    pub power: f64,
    pub foe: f64,
    /// Potions per fight in the window (None = `risk_potions`); a trainer group is one fight.
    pub potions: Option<u32>,
}

/// Per-fight battle tactics, keyed by segment name in `Params::fight_tactics`.
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct FightTactic {
    /// X items used on the opening turns, in order: `attack`, `defend`, `speed`,
    /// `special`, `dire` (limited by the bag).
    pub x: Vec<String>,
    /// Heal when HP falls below this fraction (overrides the global `heal_below`).
    pub heal_below: f64,
    /// Expendable teammates sent out to eat a hit while the fighter sets up.
    pub sacs: u32,
    /// Torrent tactic in this fight: Withdraw when its Defense stage saves a would-be KO, stall
    /// turns while above 1/3 HP (`battle.rs` `torrent_action`).
    pub torrent: bool,
    /// Before this fight, a potion heal only up to the Torrent window: heal when the HP is below the
    /// foes' best hit (with Withdraw) plus one, otherwise leave the HP alone (never heal up to full).
    pub entry: bool,
    /// Multiplier on the carry's fitted `carry_power` in this fight (1 = as fitted): the fit is one number
    /// over 16 fights, a fight whose action count it misses can be nudged (Misty: 4.4 actions against
    /// the video's 6-8).
    pub power: f64,
    /// Heal items (potions) the risk lane may spend in this fight, entry heal included (-1 = the
    /// global `risk_potions`; 0 = "never heal in Brock").
    pub potions: i32,
    /// This fight's risk-lane `risk_power` / `risk_foe` (0 = the global value). The rivals' and
    /// leaders' fights carry the human's own skill (switching, sacrifices, X items) that the timing
    /// lane's `carry_power` stands in for; their risk lane runs at that same stand-in.
    pub risk_power: f64,
    pub risk_foe: f64,
    /// The carry's Torrent boost is on for the whole fight (timing lane only): the WR enters these fights at
    /// or under a third of its HP (Koga 33/120, Sabrina 43/135, Giovanni 35/143, Bruno 48/156, Agatha 51/159:
    /// `human-run/video-analysis/data/calib/v2-mid-fights.md`, `v3-e4r1.md`), the model's carry at full HP.
    pub free_torrent: bool,
}

impl Default for FightTactic {
    fn default() -> Self {
        FightTactic {
            x: vec![],
            heal_below: -1.0,
            sacs: 0,
            torrent: false,
            entry: false,
            power: 1.0,
            potions: -1,
            risk_power: 0.0,
            risk_foe: 0.0,
            free_torrent: false,
        }
    }
}

/// A stop at a Poké Mart after the named segment, buying balls with the money on hand
/// (money model only): up to `poke`, `great`, `ultra` balls in that order, if the mart on that leg
/// of the route sells them (`LavenderTown_Mart` Great from Lavender, `FuchsiaCity_Mart` Ultra from
/// Fuchsia). With any visit listed the on-demand buying of `money_model` is off.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Mart {
    pub after: String,
    pub poke: u32,
    pub great: u32,
    pub ultra: u32,
    /// MODEL CHANGE (model honesty 2, journal 2026-11-22 model-honesty-2): the counts are targets, not
    /// quantities: the human tops the bag up to them, and the mart's frames are paid only when something
    /// is bought. Off = buy the listed quantities and always pay the visit.
    pub topup: bool,
    /// MODEL CHANGE (same, needs `potion_bag_from`): potions in the bag after this stop (top-up target), at
    /// the potion tier of this segment (`potion_hp`; Potion 300, Super 700, Hyper 1200, `items.json`).
    pub potions: u32,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Params {
    pub name: String,
    pub starter: String,
    /// Route order: `old` (the original: Surge before Rock Tunnel, dex fill after the first Hall of
    /// Fame) or `wr` (the world record's order, all 60 catches before the League:
    /// `human-run/video-analysis/wr-3.25.25-main97.md`, `route_wr.rs`).
    pub route_style: String,
    /// `FR` or `LG`: selects the wild tables (trainers are identical, `docs/glitchless-run/plan.md` §5).
    pub version: String,
    /// Reset the starter unless the sum of its six level-5 stats reaches this.
    pub starter_min_total: u32,
    /// Instead of restarting from New Game, save in Oak's lab before choosing and soft-reset to
    /// Continue for every bad starter. The run timer keeps going (an assumption about the rules:
    /// the category starts the timer at New Game), each re-roll costs `reroll_frames`.
    pub starter_save_reroll: bool,
    /// Boot, logo, title, Continue, and choosing the ball again (guess: 646 boot + ~400 load +
    /// ~900 choose, before `text_factor`).
    pub reroll_frames: u32,
    /// Per-stat minimums at level 5, in the order HP, Atk, Def, Spe, SpA, SpD (0 = no check).
    pub starter_min_stats: [u32; 6],
    /// Each mashed input is late by U{0..jitter_n} frames.
    pub jitter_n: u32,
    /// Reaction delay after an unpredictable event: U{react_lo..react_hi} frames.
    pub react_lo: u32,
    pub react_hi: u32,
    /// Human slowdown on text/menu frames relative to the frame-perfect floor.
    pub text_factor: f64,
    /// Human slowdown on walking relative to a straight tile count.
    pub path_overhead: f64,
    pub bike: bool,
    pub teleport_abra: bool,
    /// Split-reset aggressiveness: 0 resets only when even the best case cannot make the
    /// target, 1 resets whenever the mean remaining time cannot.
    pub reset_aggr: f64,
    /// Per-split override of `reset_aggr`, by segment name.
    pub reset_aggr_at: std::collections::HashMap<String, f64>,
    /// Optimal-stopping reset table (`optstop.rs`): per rung name, per split, the run-clock seconds
    /// above which the human resets at that split. A split without an entry keeps the
    /// `reset_aggr` formula; the best-case floor test always applies.
    pub reset_table: std::collections::HashMap<String, std::collections::HashMap<String, f64>>,
    /// Second variable of the reset rule (`optstop.rs`): per rung name, per split,
    /// `[kind, reference, seconds per unit]` with kind 1 = species caught, 2 = lead level; the
    /// split's cutoff becomes `reset_table + seconds * (x - reference)`.
    pub reset_adj:
        std::collections::HashMap<String, std::collections::HashMap<String, (u8, f64, f64)>>,
    /// More segments after which the human checks the reset rule (the badge splits, the Hall of
    /// Fame and Oak's check are always splits).
    pub extra_splits: Vec<String>,
    /// Reset estimates before Oak's check use the species caught so far: the fill still to come is a
    /// fitted `base + slope * (60 - species)` from the pilot, instead of the average fill. At Oak's
    /// check the remaining fill is added too.
    pub dex_resets: bool,
    /// Fight with the turn-level simulation of `battle.rs` (decomp damage formula, stats, moves, the
    /// trainers' real mons) instead of the level-ratio shortcuts; `type_floor`, `team_bonus`,
    /// `type_strength` and the logistic loss curve are then unused.
    pub battle_sim: bool,
    /// Experimental overrides of uncalibrated model constants by name (sensitivity studies):
    /// `level_up`, `trainer_outro`, `whiteout`, `p_event`, `p_lose_center`, `p_lose_slope`,
    /// `weaken_ko`, `weaken_hp`.
    pub tune: std::collections::HashMap<String, f64>,
    /// `poke`, `great` or `ultra`.
    pub ball: String,
    pub weaken: bool,
    /// Catch new Kanto species met while walking (otherwise flee everything).
    pub catch_on_pass: bool,
    /// While passing (not in a dedicated hunt) only throw at species with at least this catch
    /// rate (`species_info.h` `catchRate`).
    pub pass_min_catch: u32,
    /// Hunts leave species below this catch rate alone (and do not wait for them).
    pub hunt_min_catch: u32,
    /// Fill hunts ride the bike where the map allows it (`allow_cycling`).
    pub hunt_bike: bool,
    /// Model the Safari Zone's own rules for hunts in it: 600 steps and 30 Safari Balls per
    /// entry, the Safari catch factor and the species' flee rate
    /// (`decompiled/src/battle_main.c:2284-2287`, `battle_script_commands.c:9497`,
    /// `battle_ai_script_commands.c:1715-1732`).
    pub safari_model: bool,
    /// Rocks thrown before the first Safari Ball (each doubles the catch factor and the flee rate).
    pub safari_rocks: u32,
    /// Track prize money, ball stock and prices: balls are bought in batches as marts (and money)
    /// allow instead of being free and unlimited. Prices `items.json`, prize money
    /// `battle_script_commands.c:5373`.
    pub money_model: bool,
    pub marts: Vec<Mart>,
    /// Wild-encounter frame costs measured on libmgba (`human-run/calibration.md`) instead of the
    /// original guesses.
    pub calib_enc: bool,
    /// Grass steps per walking segment from the decomp's metatile encounter attribute along the shortest
    /// path (`human-run/tools/pathenc.py`, `human-run/data/pathenc.json`) instead of guesses.
    pub enc_path: bool,
    /// Hunts walk the tiles from the nearest Fly point to the site (`flydist.py`) instead of the plan's
    /// guessed `detour_tiles` (the table wins; sites it lacks keep their guess).
    pub detour_map: bool,
    /// The walk to a hunting site is by bike (6 frames per tile instead of the run's 8).
    pub detour_bike: bool,
    /// With `enc_path`: walk the path that pays up to 50 tiles per grass tile (more tiles, fewer
    /// encounters) instead of the shortest.
    pub avoid_grass: bool,
    /// Boot with a cartridge save that already holds Fast text, battle scene Off, style Set and
    /// L=A (`play/optsave.rs`; journal 2026-11-27 sound-seed: New Game keeps the options), pick
    /// NEW GAME on the main menu, and skip the bedroom Options trip (`early.rs` `options()`).
    pub options_save: bool,
    /// Battle turn, per-mon and trainer-intro frames measured on libmgba (`calibration.md`)
    /// instead of `battle_scale` times the guessed constants.
    pub calib_battle: bool,
    /// Battle frame constants fitted to the world-record video's measured fight durations
    /// (`human-run/video-analysis/data/calib/v1..v4`; overrides `calib_battle`): the human factor
    /// is already in them, `text_factor` is not applied again.
    pub calib_wr: bool,
    /// Fidelity audit 2026-11-14 (`human-run/journal/2026-11-14-18-00-fidelity-audit.md`): walking,
    /// doors, speeches and bag trips between Elite Four rooms, which the fight constants (fitted to
    /// the video's battle-to-battle durations) do not contain. Frames per room are the WR's split
    /// window minus the WR's fight duration (`wr-3.25.25-main97.md`, `wrsplits.rs`). `route_style = "wr"`
    /// only; 0 = off.
    pub league_transit: bool,
    /// Frames taken off every `league_transit` segment: the constants were the WR split window minus
    /// the WR fight duration (intro to the defeated box), but the model charges the defeat text
    /// (`outro`, 240 frames) after each trainer fight on top, so the room-to-room walk was counted
    /// with it twice (R2 chain model windows +14 s each). 240 = one outro. 0 = off.
    pub transit_outro: u32,
    /// Same audit: extra death probability per named segment (trainer fights and groups), for the
    /// losses the fight engine's tidy human does not have: the runner's deaths list of the
    /// 2026-11-12 stream (brock x5, sammy x2, liam, rival 1, rival 2 in 12 attempts past the
    /// starter gate, `stream-2026-11-12-main97.md`) and "Brock-split win 75% on a good day, 2/12 and
    /// 3/14 on bad days" (`STRATEGY.md` 4, 7). guess for every value; empty = off.
    pub hazard: std::collections::HashMap<String, f64>,
    /// Same audit: multiplier on the fitted trainer intro and per-enemy-mon overhead for every
    /// battle that is not an Elite Four / Champion fight (0 or 1 = off). The model's eight
    /// non-League fights of the WR video run 727 s against the video's 596 s (1.22x) with the
    /// League fights at 1.0x (`frlg-human splits`, fight table); 0.71 closes that gap.
    pub trainer_fit: f64,
    /// Same audit: the post-Hall-of-Fame chain (Mt. Ember, Icefall Cave, Five Island, the Warehouse
    /// interior, the Celio hand-in) costs 342 s more than the guessed frames of `route_wr.rs`, the
    /// difference between the WR's Champ 1 -> Rocket Warehouse splits (18:58) and the model's
    /// (13:15), spread over the scenes the WR scene log places there.
    pub postgame_calib: bool,
    /// R2 fidelity (journal 2026-11-15): the post-game chain's events from the decomp instead of
    /// text lumps: the Mt. Ember cave door's two Rocket grunts (GRUNT_43 / 44), Kindle Road and the
    /// Ruby Path at their `frlg-mapgraph` tile counts, the Icefall Cave and Five Island walks at their
    /// tile counts, and the Meadow's forced grunt (GRUNT_50). With `postgame_calib` the text lumps
    /// `mt-ember-ruby-climb` and `five-island-resort` shrink to `ruby_text` / `resort_text` frames so
    /// the Icefall and Warehouse split windows keep the WR's times.
    pub postgame_events: bool,
    /// `postgame_events` + `postgame_calib`: frames of the Ruby-at-Celio text lump left after the events.
    pub ruby_text: u32,
    /// Same for the Five Island lump.
    pub resort_text: u32,
    /// Same audit: Persim Berry (Misty), Black Glasses swaps (Lavender rival, Lorelei) and the
    /// Mark-guy / potion shopping menus (`STRATEGY.md` sections 4, 6): bag trips in frames.
    pub item_swaps: bool,
    /// `item_swaps`: the Persim Berry is fetched for Misty (default). false skips the berry trip,
    /// saving `persim_frames` of the 810-frame `persim-and-potions` bag segment; the cost (confusion
    /// self-hits, extra potions) is a plan choice in `fight_tactics.misty` (stream 2026-11-14 A1:
    /// no Persim, potions 7 -> 1, "really bad Misty fight"). guess: 300 frames.
    pub persim: bool,
    pub persim_frames: u32,
    /// Same audit: probability that one player action in a battle is a menu slip (wrong move row,
    /// Right+A on the same frame, a late A): the turn goes to another move of the set and the foe
    /// acts as usual. guess; `STRATEGY.md` section 4 (T10 2:49:21 "kick-select input errors nearly
    /// killed runs"), section 1.3 (late-day errors, T03/T10). 0 = off.
    pub menu_slip: f64,
    /// Value factor of a scarce-PP move (Blizzard / Fire Blast, base PP <= 5) in the player's move choice unless it
    /// kills. 0.6 rations Blizzard for Lance; the WR video and the 2026-11-14 stream Blizzard Gyarados at once
    /// (`video-analysis/data/calib/league-*.json`), 1.0 = no rationing.
    pub scarce_factor: f64,
    /// Fidelity fit 2026-11-14 (`human-run/journal/2026-11-14-22-00-fidelity-fit.md`): per segment
    /// probability that the attempt ends there for good (a death the human does not salvage:
    /// a whiteout in the League sends him back to the first room, one in a mid-game fight loses
    /// the pace and the items). Fitted to the runner's observed attempts
    /// (`video-analysis/data/accepted-runs.json`, `tools/fit_attempts.py`); applies only in
    /// evaluation runs (a rung is set), not in the no-reset pilot or `splits`/`dist`.
    /// Segments absent from the map have none. Empty = off.
    pub fatal: std::collections::HashMap<String, f64>,
    /// Same fit: execution-loss events (a run of missed Mega Kicks and the special-move fallback,
    /// a bad Safari, Power Plant duplicates, extra cave encounters, ...) that cost `Exp(mean_s)`
    /// seconds with probability `p` when the named segment completes. Costs from the runner's own
    /// quotes (`STRATEGY.md` section 8), probabilities mostly guesses (each entry says which).
    pub slow: Vec<SlowEvent>,
    /// Multiplier on every `slow` probability (sensitivity knob, 1 = the plan's values).
    pub slow_scale: f64,
    /// Same fit: extra execution noise on every WR split window (the stretch between two LiveSplit
    /// splits, `wrsplits::WR_SPLITS`): the window's elapsed time is scaled by a mean-preserving
    /// lognormal with this sigma, on top of whatever the window's own events draw. The runner's
    /// windows vary 7.3% rms (deep run against the LG PB, 13 windows) against the model's 6.5%;
    /// the model's own Icefall, Warehouse and Bike windows are near-deterministic (1-4%).
    /// 0 = off.
    pub win_cv: f64,
    /// R2 fidelity (journal 2026-11-15): frames Mewtwo's fights wait for its own HP bar per full bar of
    /// HP moved (damage taken plus items healed). The bar slides 1/384 of its length per frame
    /// (`decompiled/src/battle_interface.c:1844-1845,1955-2012`, one `MoveBattleBar` call per frame,
    /// `battle_controller_player.c:999-1013`): 384 reproduces the game. Applied to the lone-Mewtwo
    /// R2 fights only (the fitted `turn` already averages the carry's bar in the others). 0 = off.
    pub mewtwo_hp_bar: f64,
    /// R2 fidelity: extra frames for each in-fight heal item turn (Hyper Potion / Full Restore) of a
    /// Mewtwo fight, on top of `turn`: the bag has to be scrolled to the item and the party screen
    /// opened. Fitted to one observation: Champion 2's Arcanine window runs 32 s for two actions with a
    /// heal turn against ~22 s for two plain actions (`video-analysis/data/calib/v4-e4r2.md`, 4 s
    /// sampling, so +-4 s). 0 = off.
    pub mewtwo_heal_extra: f64,
    /// R2 fidelity: Mewtwo gains exp from every R2 foe (Slow growth, `GROWTH_SLOW`
    /// `decompiled/src/data/pokemon/species_info.h:4381`, `EXP_SLOW(n) = 5 n^3 / 4`
    /// `experience_tables.h:4`), so it levels 70 -> 73 across the round as in the video
    /// (`human-run/video-analysis/data/calib/v4-e4r2.md`): each level-up costs `level_up()` frames and
    /// its stats follow the level.
    pub mewtwo_levels: bool,
    /// Mewtwo's four slots carry their PP between fights (`Cmd_ppreduce`; refilled at a Centre, a
    /// whiteout, an Elixir / Max Elixir before a trainer fight). Off = full PP every fight (old model).
    pub mewtwo_pp: bool,
    /// With `mewtwo_pp`: top Mewtwo up before a League fight when its Psychic PP is below this (0 = only
    /// when a slot is empty or Fire Blast is below 3, the carry's rule).
    pub mewtwo_pp_floor: i32,
    /// Mechanics model (journal 2026-11-16): `MonGainEVs` stops at 510 total EVs (255 per stat);
    /// `decompiled/src/pokemon.c:5512-5595`. Off = per-stat cap only (the old model).
    pub ev_cap: bool,
    /// Mechanics model: a mon's stats change only when `CalculateMonStats` runs (level-up, Rare Candy,
    /// evolution), not when `MonGainEVs` writes the EV bytes (`pokemon.c:5591-5593` only `SetMonData`s the
    /// EV; stats are cached). The carry and Mewtwo fight with the EVs they had at their last level-up.
    pub ev_lag: bool,
    /// Mechanics model: Mewtwo gains EVs from every R2 foe it defeats (`MonGainEVs`, the foe's `evYield_*`).
    pub mewtwo_evs: bool,
    /// Mechanics model: the carry holds Black Glasses from the equip swap on (`black-glasses-swap`):
    /// Dark moves (Bite) use `spAttack * 110 / 100` (`HOLD_EFFECT_DARK_POWER`, `pokemon.c:1468`, param 10
    /// in `items.json`).
    pub black_glasses: bool,
    /// Mechanics model: in League fights the human plays the carry inside Torrent (<= 1/3 HP: Water moves
    /// x1.5, `CalculateBaseDamage`) like the WR runner (Lorelei/Bruno/Agatha at 28-54 of 153-162 HP in
    /// `v3-e4r1.md`): no pre-fight heal while the carry sits in the window the next foes' best hit allows,
    /// and the in-fight Torrent tactic (Withdraw, stall turns) is on.
    pub league_torrent: bool,
    /// Mechanics model: after this segment the human buys a Mystic Water at the Celadon Game Corner prize
    /// counter (1,000 coins, `src/strings.c:537`; 50 coins cost 1,000 yen, `strings.c:425`, so
    /// `mystic_cost` = 20,000 yen) and the carry holds it instead of the Black Glasses: Water moves use
    /// `spAttack * 110 / 100` (`HOLD_EFFECT_WATER_POWER`, `pokemon.c:1471`). Empty = never bought.
    pub mystic_after: String,
    pub mystic_cost: u32,
    /// Frames of the prize-counter trip (walk, exchange text, equip).
    pub mystic_frames: u32,
    /// Mewtwo's moves that a TM teach never replaces (default Psychic and Recover, the old model).
    /// The WR's Mewtwo runs Psychic / Fire Blast / Safeguard / Earthquake (`v4-e4r2.md`), i.e. it keeps
    /// Safeguard and loses Recover.
    pub mewtwo_keep: Vec<String>,
    /// Which rod the fish hunts use: `mixed` (the old model: all ten slots), `old`, `good` or
    /// `super`. A real rod costs a trip: Old Rod Vermilion, Good Rod Fuchsia, Super Rod Route 12
    /// south of the Snorlax (`decompiled/data/maps/*House*/scripts.inc`).
    pub rod: String,
    /// Segments (by name) where Repels are used on the grass once a mart sells them (Pewter: Repel 100 steps, Lavender: Super
    /// 200, Fuchsia: Max 250; `items.json`, `wild_encounter.c:286,601`). A repel blocks every
    /// encounter whose level is below the lead's.
    pub repel_on: Vec<String>,
    /// Balls bought per mart visit.
    pub ball_batch: u32,
    /// Throw bait first at species whose escape factor (`safariZoneFleeRate * 100 / 1275`, at
    /// least 2) is at least this (0 = never). Bait halves the catch factor (min 3) and quarters
    /// the flee factor for 2-6 turns.
    pub safari_bait_from: u32,
    /// Fight (instead of fleeing) wild encounters that are not catch targets.
    pub fight_wild: bool,
    /// Fight non-target wild encounters while the carry is below this level (else flee).
    pub fight_until_level: u32,
    /// PLAN (r2a controller run, journal 2026-11-24-18-00-r2a): a wild encounter is fought for exp
    /// (`fight_wild` / `fight_until_level`) only while the carry has at least this fraction of its max HP;
    /// below it the human runs. 0 = no floor (the old rule). Shared by the simulator and the controller
    /// (`sim::fights_wild`).
    pub wild_fight_floor: f64,
    /// Controller only (journal 2026-11-27 encounter-seed): the walker's price of one step on an
    /// encounter tile, in hundredths of a step (`play/walk.rs`). 25 = the old tie-breaker; a large
    /// value plans the fewest-grass path (the encounter-seed route).
    pub walk_grass_cost: u32,
    /// Effective-level multiplier of a full team over the lone carry (guess).
    pub team_bonus: f64,
    pub hunts: Vec<Hunt>,
    pub specials: Vec<Special>,
    /// Evolutions as dex currency (stones, candies, lead-swap levels), see `Evolve`.
    pub evolutions: Vec<Evolve>,
    /// Safari: leave the zone for good once this many new species were caught in it (0 = use the
    /// whole 600 steps / 30 balls; the WR route plans 7-10 and leaves,
    /// `video-analysis/STRATEGY.md` 5.3).
    pub safari_stop: u32,
    /// Ball rule under the money model, by the species' catch rate (`species_info.h`): at least
    /// `poke_from` is thrown a Poke Ball, below `ultra_below` an Ultra Ball, else a Great Ball
    /// (0 / 0 = the plan's single `ball`).
    pub poke_from: u32,
    pub ultra_below: u32,
    /// Drop the Power Plant detour (fly to Lavender, surf to the plant and back) and every hunt
    /// anchored to it (`route_wr.rs`).
    pub skip_powerplant: bool,
    /// Frames of one PC visit (withdraw / deposit between a catch and the evolution or trade that
    /// needs it): charged once per anchor when the mon was caught after the party was full (0 = free,
    /// the old model).
    pub pc_frames: u32,
    /// Segments (by name) where a passing wild encounter is never caught even with `catch_on_pass`
    /// (the WR runner's "never catch anything on Route 1", `STRATEGY.md` 4).
    pub pass_off: Vec<String>,
    /// `Evolve` via `level`: the pre-evolution must be within this many levels of its evolution level
    /// when caught (it levels by taking part in fights; a guess).
    pub level_gap: u32,
    pub grinds: Vec<Grind>,
    /// TM / tutor teaches (battle_sim).
    pub tms: Vec<Teach>,
    /// X-item purchases (battle_sim; money model pays for them).
    pub xbuys: Vec<XBuy>,
    /// Elixir pickups (battle_sim).
    pub elixirs: Vec<ElixirPickup>,
    /// Per-fight tactics by segment name (battle_sim).
    pub fight_tactics: std::collections::HashMap<String, FightTactic>,
    /// Global heal threshold in battle: use an item below this HP fraction.
    pub heal_below: f64,
    /// Rare Candies picked up on the route are eaten on the spot instead of kept for the League
    /// (the WR run is Lv20/27/41 at Misty/SS Anne/Koga but only Lv50 at the League:
    /// `human-run/video-analysis/data/calib`).
    pub candy_early: bool,
    /// With `candy_early`, only the first this-many candies are eaten on the spot; the rest are kept
    /// for the League.
    pub candy_early_n: u32,
    /// Multiplier on the starter-line carry's Attack and Special Attack in `battle_sim` fights.
    /// The exact engine needs 1.5-4x the WR video's player actions in 10 of its 16 measured fights
    /// (`frlg-human splits` fight table); the WR carry has a 30-IV SpA and a Rash nature, 6-12
    /// X Specials per big fight sequence and plays at 1/3 HP for Torrent, none of which the engine's
    /// carry reproduces. 1.0 = the engine as audited; a value fitted to the video is a stand-in, not a
    /// mechanism.
    pub carry_power: f64,
    /// The same stand-in for the caught Mewtwo (R2 fights: the engine needs ~1.5x the WR video's
    /// actions with Mewtwo; no Torrent there, so this is the residual the Rash/IV/X lines do not explain).
    pub mewtwo_power: f64,
    /// `carry_power` for League fights only (0 = same as `carry_power`). The League is where the
    /// model's lone carry most visibly falls short of the WR run's (EVs, held type boosters, X lines
    /// the engine does not play); fitted to the video's League action counts, see the journal.
    pub league_power: f64,
    /// Max Elixirs a non-League fight leaves in the bag for the League ("Max Elixir between E4
    /// fights", `human-run/video-analysis/STRATEGY.md`; the exact engine's Blizzard (5 PP) is empty
    /// by Lance otherwise).
    pub league_max_reserve: u32,
    /// Outside the League the last `league_elixir_reserve` plain Elixirs also stay in the bag (the WR
    /// carries an Elixir and a Max Elixir into Round 2, `video-analysis/data/calib/v4-e4r2.md`). Only
    /// matters with `mewtwo_pp`; 0 = the old rule.
    pub league_elixir_reserve: u32,
    /// Heal items the bag holds at the start of each League round: `xbuys[].heals` (Hyper Potions)
    /// count first, the Indigo mart tops up to this many at `league_heal_price` while the money
    /// lasts (the WR run: "two heals + a Max Elixir between E4 fights; Full Restores sparingly",
    /// `STRATEGY.md`; the bag contents themselves are a guess).
    pub league_heals: u32,
    /// Price of a heal topped up at the Indigo Plateau mart at a round's start: Max Potion 2500
    /// (`IndigoPlateau_PokemonCenter_1F_Items`, `items.json`; Full Restore is 3000).
    pub league_heal_price: u32,
    /// Between League fights the human spends one heal item when the fighter is below this
    /// HP fraction (bag trip, `ctx.turn()` frames).
    pub league_preheal: f64,
    /// Lookahead rollouts per candidate action in contested League fights (0 = the greedy
    /// human); see `battle::fight`.
    pub league_rollouts: u32,
    /// An X item is only used against a foe the fighter's best attack needs this many hits to drop
    /// (1 = the old "always set up"); a runner does not spend a turn on an X item before a KO.
    pub setup_min_turns: u32,
    /// Before a fight, heal with items when the carry is below this HP fraction (up to 0.85). The WR
    /// run walks into most fights at 1/3 HP or less to keep Torrent active
    /// (`human-run/video-analysis/data/calib/v2-mid-fights.md`: Koga 33/120, Giovanni 35/143, ...).
    pub preheal_below: f64,
    /// Moves the carry never forgets when a new one needs a slot.
    pub keep_moves: Vec<String>,
    /// Cure a status that outlives a battle with the matching item (frames + money).
    pub cure_status: bool,
    /// Fetch TM28 Dig on the first Cerulean visit, before the rival (the Rocket is
    /// there from the start: `data/maps/CeruleanCity/map.json:67`'s hide flag is never
    /// set anywhere in the decomp).
    pub early_dig: bool,
    /// Skip the Cerulean Rocket and TM28 Dig altogether (the WR run does not use Dig).
    pub no_dig: bool,
    /// Fight Erika after the Pokémon Tower leg (fly-celadon lands beside the gym): the
    /// carry is ~2 levels higher and usually evolved.
    pub erika_after_tower: bool,
    /// Structural route-order variants of the WR order (`route_wr.rs`), by name: `warden_early`,
    /// `erika_cycling`, `erika_pre_silph`, `surge_early`, `safari_after_koga`, ... Empty = the WR
    /// run's own order.
    pub route_variants: Vec<String>,
    /// Reset unless the carry's stats at its first evolution reach these minima
    /// (HP, Atk, Def, Spe, SpA, SpD; 0 = no check). A later check resolves IVs far finer
    /// than level 5 can: Wartortle at 16 has SpA 25-30 across IVs, so "SpA >= 30" is a
    /// top-decile gate — the WR's reported rule.
    pub evo_min_stats: [u32; 6],
    /// Pokémon Center stops inserted after the named segments (restore HP, PP, status
    /// and fodder). Each costs `extra_heal_frames` (walking in, the nurse's text,
    /// walking out; guess) before `text_factor`.
    pub extra_heals: Vec<String>,
    pub extra_heal_frames: u32,
    /// Escape-Rope out of dungeon fill sites instead of walking back (rope 550,
    /// `items.json`; one use per entry).
    pub rope_fills: bool,
    /// Escape-Rope out of Cerulean Cave after the Mewtwo catch (the walk segment
    /// otherwise pays the way back).
    pub rope_cerulean_cave: bool,
    /// Fallback hunts, tried in order when Oak's check finds fewer than 60 caught.
    pub fill: Vec<Hunt>,
    pub stones: Vec<String>,
    /// Clemi skip (docs/tricks/clemi-skip.md): an L press during the caught jingle opens the
    /// Help menu, which kills the SE the "Gotcha!" text waits on. Measured on tier 1
    /// (frlg-calib --clemi, 2026-11-13): good presses save 170-230 floor frames per successful
    /// catch; the model credits a conservative 140 (late presses save less, misses save none).
    pub clemi_skip: bool,
    /// Trainer groups the human walks around (by segment name).
    pub skip_groups: Vec<String>,
    /// Trainer count override per aggregated group (the others in the group are walked around).
    pub group_n: std::collections::HashMap<String, u32>,
    pub mewtwo: bool,
    /// Extra wild battles for exp before the first Elite Four / before the rematch.
    pub grind_pre_e4: u32,
    pub grind_pre_rematch: u32,
    /// Level and base exp yield of what the human grinds on.
    pub grind_level: u32,
    pub grind_yield: u32,
    /// Effective-level multiplier for a caught Mewtwo (guess).
    pub power_bonus: f64,
    /// Scales battle turn and per-mon overhead frames (sensitivity knob; 1.0 is the guess).
    pub battle_scale: f64,
    /// Human mistakes (wrong menu slot, wall bump, missed turn): events per 100 tiles walked
    /// and per 100 menu inputs, each costing U{60..300} frames. 0 = the v1 model without them.
    pub mistake_rate: f64,
    /// Weight of the type-matchup model on trainer battles (0 = off: every trainer is type
    /// neutral except the hand-set Brock factor; 1 = full). guess.
    pub type_strength: f64,
    /// Torrent/Blaze/Overgrow: effective-level bonus in close fights while the fighter is the
    /// starter line (the 1.5x STAB boost at <= 1/3 HP). guess.
    pub ability_bonus: f64,
    /// Lowest matchup multiplier: the human swaps in a covering team mon rather than fight a
    /// 4x-resisted matchup with the carry. guess.
    pub type_floor: f64,
    /// Use the sight-cone audit (`human-run/tools/forced.py`) for which trainers the route cannot
    /// walk around, instead of the earlier guessed groups.
    pub audited_forced: bool,
    /// Second audit (`human-run/tools/silph_audit.py`, `forced-audit.md` round 2): Silph Co. card-key
    /// doors and the Vermilion gym barrier modelled. 0 = off (earlier plans: `skip_groups` decides
    /// the four optional groups). 1 = the cone-forced trainers are fought whatever `skip_groups`
    /// says (Silph 11F Grunt2, Vermilion gym Tucker) and the door / quiz texts are charged.
    /// 2 = pessimistic: rotating trainers on the path count too (Silph 5F Grunt1, one of the
    /// Vermilion gym's two LOOK_AROUND trainers).
    pub audit2: u32,
    /// `random` (a random starter per attempt, gated by `starter_min_*`) or `manip` (frame-exact
    /// presses with a table, `manip.rs`; parameters in `manip`).
    pub starter_model: String,
    pub manip: crate::manip::ManipParams,
    /// Torrent phase, up to and including this segment (empty = off): Pokémon Center stops
    /// (`extra_heals`) are skipped, no pre-fight potions, poison is not cured, the fights use the
    /// Torrent tactic and heal only under a lethal threat (the WR runner skips the PC potion, the
    /// Center and the Mom heal and keeps the starter at <= 1/3 HP through ~Lv17,
    /// `STRATEGY.md` 4).
    pub torrent_until: String,
    /// A whiteout in a fight up to and including this segment ends the attempt (the runner does not
    /// salvage early deaths: `STRATEGY.md` 7). Empty = the old retry-from-the-Center model.
    pub no_salvage_until: String,
    /// Per-segment salvage rule: after a whiteout in a fight of this segment (and its cost) the
    /// human resets when `clock + floor + a * (mean - floor)` still exceeds T, with `a` the value
    /// here (the `reset_aggr` formula); otherwise he plays on. Overrides `no_salvage_until` for
    /// that segment. `salvage_default` (>= 0) applies the same check to every other segment.
    pub salvage_at: std::collections::HashMap<String, f64>,
    pub salvage_default: f64,
    /// A whiteout in the League sends the human back to the first room: > 0 = he walks the rooms
    /// again (`league_redo` times the League clock spent so far, plus the whiteout cost) instead of
    /// resetting. 0 = reset (the old model).
    pub league_redo: f64,
    /// MODEL CHANGE (human input 2026-11-27, category practice): any whiteout ends the attempt: League
    /// (redoing from Lorelei loses so much time that continuing is almost never worth it), mid-game
    /// trainer and wild losses, and hazard deaths. Overrides `league_redo`, `salvage_at` /
    /// `salvage_default` and the retry-from-the-Center loop. Off = the old salvage rules.
    pub death_resets: bool,
    /// Save-and-reload discipline (what-if; the category rules say only that the timer starts at New Game, so a
    /// reload from an in-game save keeps the timer running): the human saves at the start of each listed
    /// segment (`reload_save_frames`: Start menu, overwrite prompt, "Saving..."), and when an attempt would die
    /// at or after it (a lost League fight, or a flat `fatal` hit, which costs `reload_fatal_frames` of the
    /// dying fight) he soft-resets and loads instead: the clock keeps what has passed plus `reload_frames`
    /// (reset, logos, Continue), the whole game state is the saved one (heal items, X items, money, HP, PP),
    /// the segments replay with fresh draws. At most `reload_max` reloads per attempt, and only while
    /// `clock + floor + reload_aggr * (mean - floor)` of the replay still fits the target.
    pub reload_save_at: Vec<String>,
    pub reload_save_frames: u32,
    pub reload_frames: u32,
    pub reload_fatal_frames: u32,
    pub reload_max: u32,
    pub reload_aggr: f64,
    /// Poison outside battle costs 1 HP per this many frames of walking/text (decomp: 1 HP per 5
    /// steps, `field_control_avatar.c:710-733`; a step is 8-16 frames; guess for the blend). 0 = no
    /// field poison. The human drinks an Antidote when the HP reaches `poison_floor`.
    pub poison_frames_per_hp: f64,
    pub poison_floor: i32,
    /// In the Torrent phase, fights without `entry` start only with HP for this many max-roll hits of
    /// the foes' best move (a potion otherwise); fights with `entry` (the YOLO fights) with one.
    pub torrent_hits: f64,
    /// Stall turns in the Torrent tactic (Withdraw is always allowed).
    pub torrent_stall: bool,
    /// Withdraw against a foe that moves first too (`Tactics::torrent_early`).
    pub torrent_early: bool,
    /// In-battle heal threshold of the Torrent phase (0 = only when a hit could KO).
    pub torrent_heal_below: f64,
    /// `carry_power` up to and including the segment `power_early_until`: the early fights (Brock,
    /// Misty, ...) use the engine's own Torrent and the real manip IVs, so the fitted stand-in is not
    /// needed there (empty = `carry_power` throughout).
    pub carry_power_early: f64,
    pub power_early_until: String,
    pub extra_fights: Vec<ExtraFight>,
    /// Risk lane (plan 930; empty = off): in every fight up to and including this segment a second,
    /// *honest* copy of the fight is played from the lane's own HP (the real HP plus what the
    /// calibrated `carry_power` hid), and a loss there is an unsalvaged death. The timing lane is
    /// untouched. Replaces the flat `fatal` of the segments it covers (remove those entries).
    pub risk_until: String,
    /// The carry's Atk/SpA multiplier in the risk lane (1.0 = the formula's own damage; the timing
    /// lane's `carry_power` 2.0 is a fitted stand-in for the human's play, not a damage claim).
    pub risk_power: f64,
    /// The foes' Atk/SpA multiplier in the risk lane: the one fitted noise knob (crits beyond the
    /// engine's, Rock Tomb rolls, speed ties, misclicks, wild Pikachu: everything the runner's
    /// 40/64/71% pass rates contain that a single fight sim does not).
    pub risk_foe: f64,
    /// Potions per fight (entry heal + in-fight) in the risk lane unless the fight's tactic says
    /// otherwise (`FightTactic::potions`).
    pub risk_potions: u32,
    /// Extra per-fight loss probability in the risk lane, by segment name (documented guesses).
    pub risk_noise: std::collections::HashMap<String, f64>,
    /// Risk lane potions are paid for out of the purse (money model; Potion 300, Super 700, Hyper 1200) and
    /// each use costs a bag turn; a fight can still spend at most its own cap. false = free and instant.
    pub risk_pay: bool,
    /// The carry leaves a risk-lane fight with the lane's HP when the lane drank potions in it
    /// (the heal was real: the timing lane loses the Torrent window it would have kept).
    pub risk_adopt: bool,
    /// Diagnostic: the timing lane's carry has no Torrent (no x1.5, no Torrent tactic); the risk lane keeps it.
    /// Measures what the Torrent state is worth downstream in the model.
    pub ablate_torrent: bool,
    /// Lane windows past `no_salvage_until` (plan 940+), in route order; see [`RiskWindow`].
    pub risk_windows: Vec<RiskWindow>,
    /// Key the lane windows by the fight, not by position: each segment takes the window it has in the
    /// order built with these `route_variants` (the order the windows were fitted on), so a reordering
    /// variant carries every fight's fitted strength with it (None = windows by position).
    pub risk_canon: Option<Vec<String>>,
    /// Do the dex fill after the first Hall of Fame, just before Oak's check, instead of before the
    /// Indigo door (the 60 caught count is only read there: `PalletTown_ProfessorOaksLab/scripts.inc`
    /// `TryStartNationalDexScene`, reached only with `FLAG_SYS_GAME_CLEAR`, i.e. after the Hall of
    /// Fame). Attempts that die in round 1 then never pay for the fill.
    pub fill_after_hof: bool,
    /// Rare Candies held back at the Indigo heal for Mewtwo (a level each, `mewtwo_levels`; 400 frames
    /// per use) instead of going into the carry for round 1.
    pub mewtwo_candies: u32,
    /// Segments skipped at run time when the attempt is behind the WR's pace; see [`CondSkip`].
    pub cond_skips: Vec<CondSkip>,
    /// A lane loss ends the attempt wherever it happens (the flat `fatal` hazards it replaces were
    /// unsalvaged deaths); without it a loss after `no_salvage_until` is an ordinary whiteout.
    pub risk_abandon: bool,
    /// With `risk_adopt`: a lane heal that leaves the carry above 1/3 HP also pauses the Torrent phase
    /// (no Center skips, no Torrent tactic) until damage brings it back inside the window.
    pub risk_torrent_lost: bool,
    /// The mons caught so far are the early fights' sacrifices (`FightTactic::sacs`).
    pub early_helpers: bool,
    /// Outside the League a sacrifice turn is the hit absorbed and nothing else (`Tactics::sac_free`
    /// false): no attack and no X item from behind the helper. Default off keeps older plans' numbers.
    pub sac_honest: bool,
    /// With `sac_honest`, the League's sacrifices are honest too (default off keeps plan 372's calibration
    /// rule there). The WR runner carries four low-level mons through both rounds and never switches
    /// (`data/calib/v3-e4r1.md`, `v4-e4r2.md`: no sacrifices seen).
    pub sac_honest_league: bool,
    /// HP of the typical sacrificial helper (a Lv5-9 mon: ~20-30 HP; a guess). A sacrifice against a foe whose
    /// damage stays under it does not faint the helper and the fighter takes the hit on the switch back
    /// (`Tactics::helper_hp`). 0 = every helper faints.
    pub helper_hp: i32,
    /// MODEL CHANGE (battle bridge, journal 2026-11-22 model-honesty): the policy drinks no potion while
    /// the fighter is asleep unless it outheals the foe's best hit (`Tactics::sleep_no_potion`). Off = the
    /// old policy.
    pub sleep_no_potion: bool,
    /// MODEL CHANGE (same journal): the potion tier the bag really holds. Non-empty: the heal per potion use
    /// outside the League's items is the level tier of `battle::heal_amount` capped by the best tier bought so
    /// far: a Potion (20 HP) from the start, each entry's `hp` from the segment after its `after` mart stop on
    /// (Super Potion 50 first sold at Cerulean, `CeruleanCity_Mart/scripts.inc:26`; Hyper Potion 200 first at
    /// Cinnabar on this route, `CinnabarIsland_Mart/scripts.inc`, or Saffron). Empty = the level tiers alone
    /// (Super Potion from L15 and Hyper from L30 wherever the carry is: the old model).
    pub potion_tiers: Vec<PotionTier>,
    /// MODEL CHANGE (same journal): balls cannot be bought on demand before the segment `ball_shop_from`
    /// (inside Viridian Forest, Route 3, Mt. Moon, Route 4 no mart is on the way). The bag then holds the
    /// `early_balls` Poke Balls bought at the Viridian mart after the parcel (`ViridianCity_Mart/scripts.inc`),
    /// paid out of the purse there. Empty = the old on-demand buying everywhere.
    pub ball_shop_from: String,
    pub early_balls: u32,
    /// PLAN (with the `sleep_no_potion` model): Awakenings bought at the Cerulean mart stop
    /// (`persim-and-potions`), 250 each; the policy wakes a sleeping fighter with one (`Action::Awaken`).
    pub awakenings: u32,
    /// MODEL CHANGE (controller run Giovanni 1 -> Koga, journal 2026-11-22-12-30-controller): Fly needs the
    /// Thunder Badge (`decompiled/src/party_menu.c:3926`, `FlagGet(FLAG_BADGE01_GET + FIELD_MOVE_FLY)`,
    /// `FIELD_MOVE_FLY` 2 in `include/constants/party_menu.h:36`). In the `wr` order without `surge_early`
    /// the Flys to Lavender (Route 16 house -> tower) and to Vermilion (tower -> Surge) come before the
    /// badge: they become bike walks through Saffron (the Tea opens the gates,
    /// `Route7_EastEntrance/scripts.inc:30`): 321 and 242 tiles (`bin/frlg-mapgraph path`).
    pub fly_badge_gate: bool,
    /// MODEL CHANGE (same run): a Game Corner prize (`buy` special, the Abra) needs the Coin Case
    /// (`CeladonCity_GameCorner_PrizeRoom/scripts.inc:15`), a gift in the Celadon restaurant
    /// (`CeladonCity_Restaurant/scripts.inc:19`), and the coins are sold 50 for 1,000 (`strings.c:425`):
    /// the prize's coins are rounded up to whole purchases and these frames are added once (restaurant
    /// detour + clerk menus; guess). 0 = the old model (no Coin Case, coins at exactly 20 each).
    pub coin_case_frames: u32,
    /// MODEL CHANGE (same run): the Vermilion Gym trash-can switches (`SetVermilionTrashCans`,
    /// `decompiled/src/field_specials.c:552`; `VermilionCity_Gym/scripts.inc`: a wrong second can resets
    /// both). The human checks the 15 cans in order until the first switch, then one random neighbour
    /// (+-1 in the row, +-5 in the column); a miss re-rolls. Cost `cans_fixed + checks * can_frames`
    /// after `surge-walk`: 170 frames a check (walk to the next can + "Nope, there's only trash"), the
    /// 53-can played branch's ~9000 frames / 53; fixed 0 (the 13-can branch's 117 s holds controller
    /// overhead a line fit would turn into a 90 s constant, more than the WR's whole window allows).
    pub trash_cans: bool,
    pub can_frames: u32,
    pub cans_fixed: u32,
    /// MODEL CHANGE (same run): frames added at the end of the named segment, measured by the playing
    /// controller against the model (one sample each; `calibration.md`).
    pub played_extra: std::collections::HashMap<String, f64>,
    /// MODEL CHANGE (same run): the Pokemon Tower 6F Marowak ghost is a forced wild battle (Marowak L30,
    /// `PokemonTower_6F/scripts.inc:9`), fought by the sim's engine after the channelers. Off = not modelled.
    pub marowak_fight: bool,
    /// MODEL CHANGE (segment-cost calibration, journal 2026-11-22-14-00-calibration, `calibration.md`):
    /// frames after the last ball of a catch, for a species new to the Pokedex: "Gotcha", "data added to
    /// the POKeDEX", the dex page (`displaydexinfo`) and the nickname prompt
    /// (`decompiled/data/battle_scripts_2.s:73-91`). Played: last ball to battle end 1028-1174 frames
    /// (8 catches, 5 Safari, 3 with Poke Balls) minus the ball itself. 0 = the old `catch_end` (130 with
    /// `calib_wr`, measured on forest bugs that were mostly owned already).
    pub catch_end_new: u32,
    /// MODEL CHANGE (same calibration): frames per ball thrown, from the action menu back to it on a
    /// miss. Played Safari misses 509-690 (8, mean 576 incl. the reaction delay); one Poke Ball miss 744
    /// with the bag. 0 = `throw_cost` (425 with `calib_wr`, the libmgba floor x1.05).
    pub throw_frames: u32,
    /// MODEL CHANGE (same calibration): a successful Run from a wild battle with the carry past level 15,
    /// after `enc_intro` and the reaction. Played: whole episodes (field to field) 636-657 frames (Gastly
    /// x3 in the tower, Pidgey L15, Voltorb L14) = enc_intro 380 + reaction ~22 + 240. 0 = 430 (`calib_wr`).
    pub flee_frames: u32,
    /// MODEL CHANGE (same calibration): leaving an unwanted Safari encounter after `enc_intro` and the
    /// reaction. Played: RUN 418-435 frames from the battle start to the field (11) plus the ~82-frame
    /// field transition = ~505 in all, i.e. 100 after the 402 of intro and reaction. 0 = 200 (guess).
    pub safari_run_frames: u32,
    /// MODEL CHANGE (same calibration): walking speed by map header in the Guess walk segments that run
    /// through gyms, the Pokemon Tower, the Rocket Hideout and Silph Co. Biking needs `allowCycling` and a
    /// map type other than indoor (`decompiled/src/bike.c:245-252`), running needs `allowRunning`
    /// (`bike.c:253-259`); gyms and the tower forbid both (`data/maps/*/map.json`): 16 frames a tile, not
    /// the bike's 6. Played: 15.1 f/tile over 120 tower tiles, 16.1 over 32 Vermilion Gym tiles.
    pub indoor_speed: bool,
    /// MODEL CHANGE (same calibration): frames of a Fly from the start menu to control on arrival (party
    /// menu, region map, flight, arrival warp). Played 809 and 848 (`fly-celadon`, `fly-lavender`).
    /// 0 = the segments' own 700 (guess).
    pub fly_frames: u32,
    /// FIT (calibration reconciliation, journal 2026-11-22-14-00-calibration): multiplier on the frames of
    /// every guessed text lump (`Src::Guess` `Kind::Text`). The WR-level skill knobs of plan 373
    /// (`text_factor`, `path_overhead`, `mistake_rate`) were set against the WR splits while the catch
    /// tail, ball misses and indoor walking were priced too low; with those measured, this one factor puts
    /// the pre-League WR window total back on the WR. A stand-in, not a measurement. 0 = 1.0.
    pub guess_text_scale: f64,
    /// MODEL CHANGE (stand-in audit 2026-11-22): the Persim Berry of `persim-and-potions` is *held* by the
    /// carry until `black-glasses-swap` and cures the first confusion right after the move that caused it
    /// (`HOLD_EFFECT_CURE_CONFUSION`, `decompiled/src/battle_util.c:2766` end of turn and `:2913` move end).
    /// Before this the berry was priced (frames) but had no battle effect, and Misty's `risk_power` 2.0
    /// stood in for it among other things. Needs `persim`. Off = the old model.
    pub persim_held: bool,
    /// MODEL CHANGE (route windows, journal 2026-11-22 route-windows): Cooltrainer Warren (Marowak 37,
    /// Marowak 37, Rhyhorn 38, Nidorina 39, Nidoqueen 39, `src/data/trainer_parties.h`
    /// `sParty_CooltrainerWarren`) is fought in the Viridian Gym next to Takashi. `forced.py` treats the
    /// gym's spin tiles as plain floor (`bin/frlg-mapgraph`), so its "Takashi only" is not a proof; the WR
    /// fights him (video run time 2:20 Marowak Lv37, 2:21 Warren's Nidoqueen), so do the 2026-11-14 stream
    /// run and the played controller run (`events.jsonl` of `fwd-main`). Off = Takashi only.
    pub viridian_warren: bool,
    /// MODEL CHANGE (route windows, journal 2026-11-22 route-windows): the frames of a non-League trainer
    /// battle as `[a, t, m]` = a per battle (sighting, swirl, intro, defeat text, prize, back to the field),
    /// t per player action, m per enemy mon knocked out (send-out, faint, exp text), level-ups at
    /// `level_up` on top. Least squares over the 79 trainer episodes of the played s11 run
    /// (`tools/cal_battles.py` episodes x the `play-battles` parties x the events' turn lines, start of the
    /// run to Victory Road): a 838, t 579, m 223, rms 450 frames. `calib_wr`'s 720 + 345 t + 630 m came
    /// from 16 long WR fights where t and m are collinear; it prices a one-shot route trainer ~1.2x the
    /// played episode, which `trainer_fit` < 1 stood in for. Non-empty replaces `trainer_fit` and the
    /// `calib_wr` intro / turn / mon terms for non-League trainers. Empty = off.
    pub trainer_cost: Vec<f64>,
    /// MODEL CHANGE (boss turns, journal 2026-11-22 boss-turns): the clock of a non-League trainer fight pays
    /// the player actions of a copy of the fight in which the carry's Attack / Sp. Atk are scaled by this
    /// factor instead of `carry_power` (same moves, items, HP and game RNG); the outcome, HP, items and exp
    /// stay with the fight at `carry_power`. `carry_power` 2.0 was fitted (16 WR fights, an older engine)
    /// to make the carry win like the WR; at 2.0 it one-shots every rival / leader mon (Cerulean rival 4
    /// actions for 4 mons; the WR: 7), and the sim takes 202 actions on the WR's 67 VOD-timed fights where
    /// the WR took 237 (`video-analysis/data/wr-fight-timing.json`). The factor is fitted so the sim's
    /// actions on that list equal the WR's: a FIT on 67 fights, not a mechanism. 0 = off.
    pub turn_power: f64,
    /// MODEL CHANGE (boss turns): `turn_power` for the rivals, gym leaders and Giovanni ([`is_boss`]); 0 = the
    /// same as `turn_power`. The WR's rival / leader fights take more actions per mon than its route fights
    /// (X items, a weak lead switched out, Torrent play at low HP, a not-best move): one factor cannot fit
    /// both, so the two are fitted separately on the same 67 fights (14 boss fights, 92 WR actions; 53 route
    /// fights, 145).
    pub turn_power_boss: f64,
    /// MODEL CHANGE (boss turns): with `trainer_cost` and `turn_power`, a non-League trainer fight's clock is the
    /// fitted price only (a + t x the copy's actions + m x KOs, level-ups, sacrifices): the input jitter, the
    /// event reactions and the risk lane's paid in-battle potions are not charged on top. The price is fitted
    /// on the WR's VOD battle times, which already hold its reactions, and the copy's actions hold its heal
    /// turns. Pre-fight bag trips (Elixirs, pre-heals, Revives) stay. Off = the old charges.
    pub tcost_whole: bool,
    /// MODEL CHANGE (non-fight windows, journal 2026-11-22 nonfight-windows): the base frames of the named
    /// `Text` / `Walk` segment (the text lump x `text_factor`, or tiles x frames per tile x `path_overhead`)
    /// are replaced by this value, measured on the WR VOD (human speed already, no factor on top). Jitter,
    /// mistakes and a walk's wild encounters stay. Each entry is cited in the journal. Empty = off.
    pub vod_frames: std::collections::HashMap<String, f64>,
    /// MODEL CHANGE (same): frames of a stone evolution scene (bag, stone, party, animation, congratulations),
    /// replacing the guess `EVO_STONE` 1100. WR VOD: four chained stone evolutions 24-26 s each. 0 = 1100.
    pub evo_stone_frames: u32,
    /// MODEL CHANGE (same): base frames of a Rare Candy evolution (bag, candy, level-up box and stats, the
    /// animation), replacing the guess `EVO_CANDY` 700 (`EVO_CANDY_EACH` per candy stays). 0 = 700.
    pub evo_candy_frames: u32,
    /// MODEL CHANGE (exp-economy audit 2026-11-22): the trainers the human actually fights, per segment, by
    /// trainer id (`decompiled/include/constants/opponents.h`, parties `src/data/trainer_parties.h`). A named
    /// `Parties`/`Group` segment gets exactly this list (fought in the given order); any other named segment
    /// gets a new `<seg>+fights` segment right after it. The sight-cone lists (`forced-audit.md`) are the
    /// fewest fights a perfect dodger needs; the played s11 controller and the runner's stream (Giovanni 1
    /// at Lv36, Koga at Lv41/42) fight about 35 more, which is why the sim's carry was 4-5 levels short.
    /// Empty = the old model (cone-forced trainers only).
    pub fight_lists: std::collections::BTreeMap<String, Vec<String>>,
    /// MODEL CHANGE (Koga audit 2026-11-22): a trainer's `ITEM_FULL_HEAL` is not an HP heal. The engine counted
    /// every heal item as a full HP restore at < 1/4 HP; the game's AI uses a Full Heal only as a status /
    /// confusion cure (`AI_ITEM_CURE_CONDITION`, `decompiled/src/battle_ai_switch_items.c:606-638`; Hyper Potion
    /// is `AI_ITEM_HEAL_HP`, `:599-605`). Misty, Surge, Erika, Koga, Sabrina and Blaine carry one
    /// (`src/data/trainers.h`). On = their HP heals drop by one (the cure itself is not modelled). Off = old.
    pub ai_cure_items: bool,
    /// MODEL CHANGE (model honesty 2, controller-2 bug 1): Victory Road's boulders need Strength
    /// (`decompiled/data/maps/VictoryRoad_1F/map.json` `EventScript_StrengthBoulder`), and `warden-strength`
    /// taught HM04 to nobody. At `victory-road` the human needs a party mon that learns HM04
    /// (`src/data/pokemon/tmhm_learnsets.h`): one in the party (first six obtained) costs nothing more; one in
    /// the box is withdrawn at a Pokemon Center (`pc_frames`, free when the plan already paid a PC visit
    /// after both the Warden and the carrier's catch); with none at all the carry learns it (a forced slot).
    pub strength_carrier: bool,
    /// MODEL CHANGE (model honesty 2, controller-2 bug 3): segments where the human is in the Celadon
    /// Department Store, whose 4F sells the Fire / Thunder / Water / Leaf Stones
    /// (`CeladonCity_DepartmentStore_4F/scripts.inc`). A `buy` stone evolution before the first of them is
    /// skipped, and a Moon Stone is never bought (no mart lists it; `items.json` price 0). Empty = off.
    pub stone_shops: Vec<String>,
    /// MODEL CHANGE (model honesty 2, controller-2 bug 2): from this segment on, the risk lane's potions
    /// come out of a finite bag, filled at the plan's `marts` stops (`Mart::potions`, paid there) instead of
    /// a fresh `risk_potions` per fight paid at use; a fight can still spend at most its own cap. The bag
    /// counts uses: one bought at a Super Potion stop heals at the tier of the segment it is drunk in.
    /// Empty = off (the old per-fight budget everywhere).
    pub potion_bag_from: String,
    /// MODEL CHANGE (model honesty 2, controller-2 bug 11): the PP Ups the plan picks up go to the carry's
    /// moves in this order (move names, at most 3 each: `decompiled/src/pokemon.c` `CalculatePPWithBonus`,
    /// +20% of the base per PP Up), when picked up or as soon as the carry knows the move. Empty = off (they
    /// wait for Mewtwo, `mewtwo_pp`).
    pub carry_pp_ups: Vec<String>,
    /// MODEL CHANGE (model honesty 3, controller-v3 bug 2): a `via: "level"` evolution needs the
    /// pre-evolution to reach the level, and a mon that does not fight gains no exp: `Cmd_getexp` pays only
    /// the party mons that were sent in (`sentIn`) or hold an Exp. Share
    /// (`decompiled/src/battle_script_commands.c:3148-3175`); the evolution is checked on a level-up
    /// (`decompiled/src/battle_main.c:3896`, Rare Candy: `decompiled/src/party_menu.c:5169`) against
    /// `param <= level` (`decompiled/src/pokemon.c:5076-5078`). On: the human feeds it Rare Candies,
    /// `max(1, level - catch level)` of them out of the candy stock (a caught mon at or past the level still
    /// needs one level-up), priced like a `candy` evolution. Off = the old rule (free within `level_gap`).
    pub level_evo_honest: bool,
    /// PLAN knob for `level_evo_honest`: the most Rare Candies one `level` evolution may take (0 = no cap).
    pub level_evo_max_candies: u32,
    /// MODEL CHANGE (model honesty 3, controller-v3 bug 5): the risk lane inherits a full HP bar only from a
    /// real heal (a Pokemon Center, a whiteout), not from the timing lane's free pre-fight potions of the
    /// Torrent phase (`sim_battle` entry heal): the lane pays its own pre-fight potions out of its budget.
    /// Off = the old sync (any `hp_frac >= .999` resets the lane to full, so the free potions leaked).
    pub risk_entry_paid: bool,
    /// PLAN (model honesty 3): `center-heal@` anchors (from `extra_heals`) that run even inside the Torrent
    /// phase (which otherwise walks past every Pokemon Center), e.g. a Fuchsia Pokemon Center heal at Koga.
    pub torrent_heals: Vec<String>,
    /// MODEL CHANGE (model honesty 4, controller-v4 bug 1): a passing catch (not a hunt) of a species with
    /// catch rate below `pass_reserve_rate` is not thrown at while the bag holds at most this many balls
    /// (Safari excepted): the human keeps them for the next hunt, as the playing controller does
    /// (`play/dex.rs` `PASS_RESERVE` 8; v4 pass 1 spent 7 Great Balls on a 9 % Onix and fled from the Power
    /// Plant's 4 species). 0 = off (the old sim: passing catches eat the bag down to zero).
    pub pass_reserve: u32,
    pub pass_reserve_rate: u32,
    /// PLAN (model honesty 4): at most this many throws at a wild mon whose per-ball catch chance (first
    /// ball, `catch_prob`) is below `low_chance_below` (0 = off: `MAX_THROWS` 8 for every catch).
    pub low_chance_throws: u32,
    pub low_chance_below: f64,
    /// MODEL CHANGE (model honesty 4, controller-v4 bug 4): Safari steps walked inside the zone before the
    /// hunt at this site (the 600-step counter, `decompiled/src/safari_zone.c` `SafariZoneTakeStep`, counts
    /// every step). The route prices the walk in time (`safari-walk` 460 tiles) but the counter never saw
    /// it. Played v4 (East first): ~100 steps gate -> East grass, ~260 East hunt -> West hunt (items
    /// included; `frlg-mapgraph` 72 / 123 tiles are lower bounds: the hunt ends deep in the grass). Empty =
    /// the old ledger (only the hunts' steps count).
    pub safari_walk_steps: std::collections::HashMap<String, u32>,
    /// PLAN (model honesty 4): the hunt at this Safari site takes every step left on the counter; when the
    /// counter runs out the game warps the player to the gate ("time's up", `safari_zone.c`), so the walk
    /// back (`safari_exit_tiles` run tiles, `frlg-mapgraph` West (28,15) -> Center gate 195) is not walked.
    /// Empty = off.
    pub safari_drain: String,
    pub safari_exit_tiles: u32,
    /// PLAN (model honesty 4, Koga): Full Heals bought on the segment `full_heal_at` (Fuchsia mart, 600 each;
    /// a mart visit), used by the fight policy on a poisoned fighter (`Tactics::cures`). 0 = none.
    pub full_heals: u32,
    pub full_heal_at: String,
    /// Price of one cure and the frames of buying them (default: Full Heal 600 and a whole mart visit, 900;
    /// an Antidote, 100, added to a mart stop the plan already makes, e.g. Lavender's
    /// `LavenderTown_Mart/scripts.inc:32`: one more buy row, ~150 frames, guess).
    pub full_heal_price: u32,
    pub full_heal_frames: f64,
    // ---- Review round 1 (R3, journal 2026-11-24 r3-review-model): plan keys the playing controller follows.
    // Every default is the behaviour before R3 (the model's and, where the model was silent, the controller's).
    /// PLAN (review item 3): the rival's name. 0 = the preset name (DOWN, A on the list,
    /// `decompiled/src/oak_speech.c:1413-1440,2142`); 1 = "New name" and a one-letter name (A, START, A on an
    /// empty naming screen, `decompiled/src/naming_screen.c:494,1485,2114`). The naming screen costs
    /// `rival_name_frames` more (fades, ~85-100 frames measured by the review), and each of the rival-name
    /// prints is 2 characters shorter (the preset names are 3 letters long; `{RIVAL}` lines plus the battle
    /// strings, ~85 prints in a run, `decompiled/src/battle_message.c:2078-2081`); `rival_print_saving` is the
    /// total, spread over the `rival-*` fights (1 frame per character at Fast text,
    /// `decompiled/src/new_menu_helpers.c:27-31`; guess for the battle strings). Note the starter-manip naming
    /// table shifts with the extra frames (controller, R2).
    pub rival_name_len: u32,
    pub rival_name_frames: f64,
    pub rival_print_saving: f64,
    /// PLAN (review item 9): the free early Potions picked up, any of `bedroom_pc` (the PC's starting item,
    /// `decompiled/src/player_pc.c:101`), `route1_clerk` (the mart clerk's sample,
    /// `decompiled/data/maps/Route1/scripts.inc:4-22`), `forest_hidden` (hidden Potion at (3,22),
    /// `decompiled/data/maps/ViridianForest/map.json:272`, 4 tiles from Sammy). Frames per pickup:
    /// `early_potion_frames` (guesses: PC withdraw 420, clerk talk 300, hidden item + 8 steps 240). Each is a
    /// Potion the risk lane spends before paying for one. Empty = none (the old model and v4).
    pub early_potions: Vec<String>,
    pub early_potion_frames: std::collections::HashMap<String, f64>,
    /// MODEL CHANGE (review item 9/10): no mart sells Potions on the walked route before the Pewter mart
    /// visit after Brock (Viridian's is never entered), so the risk lane's fights up to and including `brock`
    /// can spend only the picked-up `early_potions` (free), not purse-bought ones. Off = the old model
    /// (potions bought from the purse at the moment of use, from the first fight on).
    pub early_bag: bool,
    /// PLAN (review item 9, with `early_bag`): Potions bought at the Viridian mart once the parcel is delivered
    /// (`decompiled/data/maps/ViridianCity_Mart/scripts.inc:65-68` sells Poke Ball, Potion, Antidote; 300 each,
    /// `items.json`), a mart visit of 900 frames (150 when `early_balls` already stops there; guesses).
    /// They go into the same pre-Pewter bag as `early_potions`. 0 = none.
    pub viridian_potions: u32,
    /// PLAN (review item 13): sell TM39 (Rock Tomb, Brock's prize; price 3000, sold at half,
    /// `decompiled/src/data/items.json` ITEM_TM39, `decompiled/src/item_menu.c:1933`) at the Pewter mart after
    /// Brock for 1500. `tm39_sell_frames`: the SELL menu inside a mart visit the route makes anyway for
    /// Repels and Potions (guess 360).
    pub tm39_sell: bool,
    pub tm39_sell_frames: f64,
    /// PLAN (review item 13): Poké Balls bought at the Pewter mart after Brock (it sells them,
    /// `decompiled/data/maps/PewterCity_Mart/scripts.inc` `PewterCity_Mart_Items`; 200 each, `items.json`).
    /// `pewter_ball_frames`: one buy row inside that visit (guess 150). 0 = none.
    pub pewter_balls: u32,
    pub pewter_ball_frames: f64,
    /// PLAN (review item 19): buy the Magikarp at the Route 4 Pokémon Center on the first pass (500,
    /// `decompiled/data/maps/Route4_PokemonCenter_1F/scripts.inc:1,26-101`). The simulator reads the purchase
    /// from `specials` (kind `buy`, after `route4`): true adds that entry when the plan lacks it (900 frames);
    /// false leaves `specials` alone. Default false (the v4 controller bought it late, `play/dexfin.rs:335-339`).
    pub route4_magikarp: bool,
    /// PLAN (review item 18): a Pokémon Center heal at the Route 4 Center before Mt. Moon (after
    /// `route3-trainers`), visited even in the Torrent phase; `mt_moon_heal_frames` (689 measured in v4 at the
    /// nurse, plus ~110 walk-in, guess). Default false (the model's Torrent phase walks past it).
    pub mt_moon_heal: bool,
    pub mt_moon_heal_frames: u32,
    /// PLAN (review item 11): the early Torrent line at one fight (Main97's Brock, `STRATEGY.md` 359-370);
    /// see [`EarlyTorrent`]. Default off.
    pub early_torrent: EarlyTorrent,
    // ---- Review round 1, R3 round 2 (journal 2026-11-24-22-00-r3b-model-bugs): model bugs the played early and mid
    // stages exposed (R2a / R2b journals). Default off = the model before.
    /// MODEL CHANGE (R2b bug 1): Cerulean's tree (50,18) is the only short way to Route 9 (`frlg-mapgraph` 60 tiles
    /// with Cut, 772 without) and no mon of the carry line learns HM01 (`decompiled/src/data/pokemon/
    /// tmhm_learnsets.h`). On: after `cut_hunt_after`, unless a caught species can learn HM01 (a passing Paras in
    /// Mt. Moon, `wild_encounters.json` `sMtMoon1F_LeafGreen`), the human hunts one at `cut_hunt_site` (LG Route
    /// 24/25 Bellsprout, FR Oddish) for at most `cut_hunt_steps` steps, fleeing every other species; HM01 is taught
    /// at `cut_teach_at` (`cut_teach_frames`, guess); with no Cut mon by then the walk around costs
    /// `cut_detour_tiles` run tiles (772 - 60).
    pub cut_honest: bool,
    pub cut_hunt_after: String,
    pub cut_hunt_site: String,
    pub cut_hunt_steps: u32,
    pub cut_teach_at: String,
    pub cut_teach_frames: f64,
    pub cut_detour_tiles: u32,
    /// MODEL CHANGE (R2b bug 2): the counted potion bag (`potion_bag_from`) starts after `brock` instead: the
    /// Route 3 - Rock Tunnel fights (ten Rock Tunnel / Route 9 trainers without a Center) spend only Potions bought
    /// at mart stops (`marts[].potions`: Pewter, Cerulean) or picked up (`early_potions` left over join the bag).
    /// Off = the old purse-at-use potions until `potion_bag_from` (Koga).
    pub mid_bag: bool,
    // ---- R3 round 3 (journal 2026-11-27-r3c-model).
    /// MODEL CHANGE (R3c item 3): the simulator plays `early_torrent.tackle_only` as the controller does
    /// (`play/battle.rs`: every damaging move chosen in those fights becomes Tackle while Tackle has PP; status
    /// moves such as Tail Whip and Withdraw stay the policy's). Implemented by giving the other damaging moves
    /// 0 PP for that fight in both lanes and restoring their PP afterwards. Off = the old model (the
    /// restriction documented, not simulated).
    pub tackle_only_model: bool,
    /// MODEL CHANGE (R3c item 5): there is no walk around the Cut trees. `frlg-mapgraph` finds Route 9 without Cut
    /// only through Saffron (Route 5 gate -> Saffron -> Route 8 -> Lavender -> Rock Tunnel), and the Route 5 / 6 / 7 /
    /// 8 gate guards stop the player until the Tea is given (`decompiled/data/maps/Route5_SouthEntrance/map.json`
    /// coord events on `VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES` 0, `scripts.inc:27-50` `FLAG_GOT_TEA`; the
    /// Tea is in Celadon, `CeladonCity_Condominiums_1F/scripts.inc`), and Route 9 itself has a second tree at (2,8)
    /// (`decompiled/data/maps/Route9/map.json`). So `cut_detour_tiles` is not a legal fallback. On: a human with no
    /// HM01 mon at `cut_teach_at` rides back to the Route 24 grass (`cut_rehunt_tiles` extra bike tiles: Bike Shop
    /// -> Route 24 (4,25) 87 + Route 24 -> Route 9 (1,9) 104 - Bike Shop -> Route 9 83 = 108, `frlg-mapgraph`), tops
    /// the bag up to `cut_rehunt_balls` Poke Balls at the Cerulean mart when it holds fewer balls (a mart visit + 32
    /// tiles), and hunts on the bike for at most `cut_rehunt_steps` steps. Only if that fails too is the old
    /// `cut_detour_tiles` charge kept (a stand-in for hunting on). Off = the old walk-around.
    pub cut_rehunt: bool,
    pub cut_rehunt_tiles: u32,
    pub cut_rehunt_balls: u32,
    pub cut_rehunt_steps: u32,
    pub cut_rehunt_site: String,
    // ---- R3 round 4 (journal 2026-11-27-r3d-cut).
    /// MODEL CHANGE (R3d item 1): a hunt ends when the bag is empty. With scheduled mart stops (`marts`) no ball
    /// can be bought inside a hunt (`take_ball`), and the old model kept walking the whole `steps` budget with
    /// no ball, fleeing the very species it came for (the R3c Route 25 Bellsprout hunt: 27 % of the hunts ran
    /// dry and walked their 300 steps, ~450 s). A human stops and buys balls at the next mart instead; for the
    /// Cut hunt that is `cut_rehunt`'s top-up. Off = the old walk-on.
    pub hunt_stop_empty: bool,
    /// MODEL CHANGE (R3d item 1): the HM01 carrier has to be in the party at `cut_teach_at`. With the party full
    /// (six obtained before it, `catch_seq`) a fresh catch went to the box (`decompiled/src/pokemon.c`
    /// :3686-3704 `GiveMonToPlayer`: `PARTY_SIZE` full -> `SendMonToPC`), so the teach pays one PC withdrawal
    /// (`pc_frames`, `pc_visit`). Off = the old model (a boxed carrier teaches for free).
    pub cut_box_honest: bool,
    // ---- R3e: calibration against the played runs (journal 2026-11-27-r3e-calibration).
    /// MODEL CHANGE (R3e item 1): the route crosses Route 1 three times before the forest (Oak's lab to
    /// Viridian, back to Pallet with the parcel, north again with the Pokedex: `ViridianCity_Mart/scripts.inc`
    /// parcel, `PalletTown_ProfessorOaksLab/scripts.inc` delivery, Route 1 the only link,
    /// `data/maps/Route1/map.json` connections), but the model rolls the Route 1 grass once. On adds two more
    /// `route1-encounters` wanders (same grass steps), before `deliver` and before `tutorial`. Played: Route 1
    /// encounters 4 / 4 / 3 (r2g-s31, r2j-s31, r2i-s11) against the model's 1.76. Off = one crossing.
    pub route1_rewalk: bool,
    /// MODEL CHANGE (R3e item 2): played lumps (frames, human speed already, no factor on top) that replace
    /// the base frames of the named `Text` / `Walk` segments, like `vod_frames` (which wins where both are
    /// set). Each value is the mean over the played runs of walking at the fastest transport the game allows
    /// (on foot before Pewter's Running Shoes) + warps + scripted text + menus on the stretch the segment
    /// stands for, minus what the model charges separately there (marts, pickups, Center heals); controller
    /// idle, turns, bumps and slow transport are left out. Jitter, mistakes and encounters stay. Empty = off.
    pub played_frames: std::collections::HashMap<String, f64>,
    /// MODEL CHANGE (R3e item 3): frames added after the named trainer segment: the scripted text a boss fight
    /// has that the fitted per-battle price (`trainer_cost`, 79 mostly route-trainer episodes) misses, e.g.
    /// Brock's defeat speech and the TM39 hand-over (`data/maps/PewterCity_Gym/scripts.inc:12-30`). Value =
    /// played episode minus the price at the played actions, KOs and level-ups (mean of three runs). Empty = off.
    pub post_fight_frames: std::collections::HashMap<String, f64>,
    // ---- R3f (journal 2026-11-27-r3f-league-bag): the League heal bag.
    /// MODEL CHANGE (R3f item 1): the League bag holds real items, each with its own effect
    /// (`decompiled/src/data/pokemon/item_effects.h`): a Hyper Potion heals 200 HP (:37-40), a Max Potion
    /// all HP (:32-35), a Full Restore all HP and every status (:26-30), a Full Heal every status, confusion
    /// included (:47-49, `include/constants/item_effects.h:28`). `xbuys[].heals` are Hyper Potions; the
    /// field bag's potions still held at `indigo-heal` join the League bag when their tier is the Hyper
    /// Potion (they are in the bag); the Indigo top-up buys `league_heal_item`. The fight spends Hyper
    /// Potions first for HP, a Full Heal for a status, a Full Restore when both are needed or nothing else
    /// is left. Off = the old pool (every League heal is a Full Restore, whatever was bought).
    pub league_bag_honest: bool,
    /// PLAN (with `league_bag_honest`): what the Indigo mart tops the League bag up with
    /// (`IndigoPlateau_PokemonCenter_1F/scripts.inc:54-60` sells Full Restore and Max Potion, not the Hyper
    /// Potion): `full_restore` (3000, `items.json`) or `max_potion` (2500). The price is the item's
    /// `items.json` price; `league_heal_price` is ignored then.
    pub league_heal_item: String,
    /// PLAN (with `league_bag_honest`): Full Heals (600, `items.json`; Indigo sells them, `scripts.inc:59`)
    /// the Indigo mart tops the bag up to at each round's start, before the heals. 0 = none.
    pub league_full_heals: u32,
    /// MODEL CHANGE (R3f item 2): a League whiteout costs money. `DoWhiteOut` removes `ComputeWhiteOutMoneyLoss`
    /// (`decompiled/src/overworld.c:250-268`): highest party level x 4 x 30 with 8 badges (:227-237; the
    /// League needs all 8, Route 23's gates). Off = whiteouts are free.
    pub league_whiteout_money: bool,
    /// PLAN (R3f): after a League whiteout the human respawns at the Indigo Center
    /// (`Overworld_SetWhiteoutRespawnPoint`, `overworld.c:255`; the mart is in the same room) and tops the
    /// bag up again to `league_heals` / `league_full_heals` before the rooms (a mart visit). Off = the bag
    /// carries on as it is.
    pub league_rebuy: bool,
}

/// The WR runner's early Torrent line at one fight (`Params::early_torrent`): Torrent is x1.5 Water power at
/// HP <= max/3 (`decompiled/src/pokemon.c:2500`); Sammy's poison is kept as the resource that walks the HP
/// down (1 HP per 5 steps, `decompiled/src/field_control_avatar.c:717-719`; it can faint the mon,
/// `decompiled/src/field_poison.c:104-106`, so the band's floor matters).
#[derive(Deserialize, Clone, Debug)]
#[serde(default)]
pub struct EarlyTorrent {
    /// The fight entered in the window (`brock`); empty = off.
    pub fight: String,
    /// Before that fight a poisoned carry above the window walks (in place) until its HP is at the window's
    /// top, `floor(max/3)`, but never below `entry_floor + 1` (the foes' best max roll after one Withdraw:
    /// Onix's Rock Tomb 5-7, the runner's 5/7/9 thresholds). Costs `poison_frames_per_hp` frames per HP
    /// beyond what the route's own walk already drained. A carry that is not poisoned enters as it is.
    pub steer_poison: bool,
    /// The fight is fought without stall turns (the carry is already in the window; the runner stalls only
    /// to keep Torrent when Bind misses). Off = the global `torrent_stall`.
    pub no_stall: bool,
    /// Withdraw on turn 1 against a faster foe whose max roll would KO (Onix; `Tactics::torrent_early`).
    pub withdraw_first: bool,
    /// The controller fights these trainers with Tackle only to keep the carry's HP falling (Liam);
    /// the simulator does not model the move restriction (documented, not simulated).
    pub tackle_only: Vec<String>,
    /// A poisoned carry is cured once it is in the window, before the fight (in-battle poison takes 1/8 of
    /// the max HP a turn, `decompiled/src/battle_util.c:805-806` `ENDTURN_POISON`, which kills a carry at 1/3 within
    /// three turns). The Antidote is the Viridian Forest hidden one at (28,57)
    /// (`decompiled/data/maps/ViridianForest/map.json:279-283`, review item 8: ~4 s detour) or a Pewter mart
    /// buy (`PewterCity_Mart/scripts.inc`, 100). `cure_frames`: pickup 240 + bag use 400 (guesses).
    pub cure: bool,
    pub cure_frames: f64,
}

impl Default for EarlyTorrent {
    fn default() -> Self {
        EarlyTorrent {
            fight: String::new(),
            steer_poison: false,
            no_stall: false,
            withdraw_first: false,
            tackle_only: vec![],
            cure: false,
            cure_frames: 640.0,
        }
    }
}

/// One step of `Params::potion_tiers`.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct PotionTier {
    pub after: String,
    pub hp: i32,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            name: "unnamed".into(),
            starter: "squirtle".into(),
            route_style: "old".into(),
            version: "FR".into(),
            starter_min_total: 0,
            starter_save_reroll: false,
            reroll_frames: 1950,
            starter_min_stats: [0; 6],
            jitter_n: 4,
            react_lo: 15,
            react_hi: 30,
            text_factor: 1.25,
            path_overhead: 1.12,
            bike: true,
            teleport_abra: false,
            reset_aggr: 0.0,
            reset_aggr_at: Default::default(),
            reset_table: Default::default(),
            reset_adj: Default::default(),
            extra_splits: vec![],
            dex_resets: false,
            battle_sim: false,
            tune: Default::default(),
            ball: "poke".into(),
            weaken: false,
            catch_on_pass: true,
            pass_min_catch: 0,
            hunt_min_catch: 0,
            hunt_bike: false,
            safari_model: false,
            safari_rocks: 0,
            money_model: false,
            marts: vec![],
            calib_enc: false,
            enc_path: false,
            detour_map: false,
            detour_bike: false,
            avoid_grass: false,
            options_save: false,
            calib_battle: false,
            calib_wr: false,
            league_transit: false,
            transit_outro: 0,
            hazard: Default::default(),
            trainer_fit: 0.0,
            postgame_calib: false,
            postgame_events: false,
            ruby_text: 4800,
            resort_text: 6000,
            item_swaps: false,
            persim: true,
            persim_frames: 300,
            menu_slip: 0.0,
            scarce_factor: 0.6,
            fatal: Default::default(),
            slow: vec![],
            slow_scale: 1.0,
            win_cv: 0.0,
            mewtwo_hp_bar: 0.0,
            mewtwo_heal_extra: 0.0,
            mewtwo_levels: false,
            mewtwo_pp: false,
            mewtwo_pp_floor: 0,
            ev_cap: false,
            ev_lag: false,
            mewtwo_evs: false,
            black_glasses: false,
            league_torrent: false,
            mewtwo_keep: vec![],
            mystic_after: String::new(),
            mystic_cost: 20_000,
            mystic_frames: 1800,
            rod: "mixed".into(),
            repel_on: vec![],
            ball_batch: 10,
            safari_bait_from: 0,
            fight_wild: false,
            fight_until_level: 30,
            wild_fight_floor: 0.0,
            walk_grass_cost: 25,
            team_bonus: 1.08,
            hunts: vec![],
            specials: vec![],
            evolutions: vec![],
            safari_stop: 0,
            poke_from: 0,
            ultra_below: 0,
            skip_powerplant: false,
            pc_frames: 0,
            pass_off: vec![],
            level_gap: 12,
            grinds: vec![],
            tms: vec![],
            xbuys: vec![],
            elixirs: vec![],
            fight_tactics: Default::default(),
            heal_below: 0.4,
            preheal_below: 0.5,
            candy_early: false,
            candy_early_n: 99,
            carry_power: 1.0,
            mewtwo_power: 1.0,
            league_power: 0.0,
            league_max_reserve: 2,
            league_elixir_reserve: 0,
            league_heals: 6,
            league_heal_price: 2500,
            league_preheal: 0.7,
            league_rollouts: 0,
            setup_min_turns: 1,
            keep_moves: vec![],
            cure_status: true,
            early_dig: false,
            no_dig: false,
            erika_after_tower: false,
            route_variants: vec![],
            evo_min_stats: [0; 6],
            extra_heals: vec![],
            extra_heal_frames: 700,
            rope_fills: false,
            rope_cerulean_cave: false,
            fill: vec![],
            stones: vec![],
            clemi_skip: false,
            skip_groups: vec![],
            group_n: Default::default(),
            mewtwo: false,
            grind_pre_e4: 0,
            grind_pre_rematch: 0,
            grind_level: 45,
            grind_yield: 90,
            power_bonus: 1.12,
            battle_scale: 1.0,
            mistake_rate: 0.0,
            type_strength: 0.0,
            ability_bonus: 0.0,
            type_floor: 0.0,
            audited_forced: false,
            audit2: 0,
            starter_model: "random".into(),
            manip: Default::default(),
            torrent_until: String::new(),
            no_salvage_until: String::new(),
            salvage_at: Default::default(),
            salvage_default: -1.0,
            league_redo: 0.0,
            death_resets: false,
            reload_save_at: vec![],
            reload_save_frames: 800,
            reload_frames: 1500,
            reload_fatal_frames: 3900,
            reload_max: 3,
            reload_aggr: 0.8,
            poison_frames_per_hp: 0.0,
            poison_floor: 3,
            torrent_hits: 2.0,
            torrent_stall: true,
            torrent_early: false,
            torrent_heal_below: 0.0,
            carry_power_early: 1.0,
            power_early_until: String::new(),
            extra_fights: vec![],
            risk_until: String::new(),
            risk_power: 1.0,
            risk_foe: 1.0,
            risk_potions: 3,
            risk_noise: Default::default(),
            risk_pay: false,
            risk_adopt: false,
            ablate_torrent: false,
            risk_windows: vec![],
            risk_canon: None,
            fill_after_hof: false,
            mewtwo_candies: 0,
            cond_skips: vec![],
            risk_abandon: false,
            risk_torrent_lost: false,
            early_helpers: false,
            sac_honest: false,
            sac_honest_league: false,
            helper_hp: 0,
            sleep_no_potion: false,
            potion_tiers: vec![],
            ball_shop_from: String::new(),
            early_balls: 0,
            awakenings: 0,
            fly_badge_gate: false,
            coin_case_frames: 0,
            trash_cans: false,
            can_frames: 170,
            cans_fixed: 0,
            played_extra: Default::default(),
            marowak_fight: false,
            catch_end_new: 0,
            throw_frames: 0,
            flee_frames: 0,
            safari_run_frames: 0,
            indoor_speed: false,
            fly_frames: 0,
            guess_text_scale: 0.0,
            persim_held: false,
            viridian_warren: false,
            trainer_cost: Vec::new(),
            turn_power: 0.0,
            turn_power_boss: 0.0,
            tcost_whole: false,
            vod_frames: Default::default(),
            evo_stone_frames: 0,
            evo_candy_frames: 0,
            fight_lists: Default::default(),
            ai_cure_items: false,
            strength_carrier: false,
            stone_shops: vec![],
            potion_bag_from: String::new(),
            carry_pp_ups: vec![],
            level_evo_honest: false,
            level_evo_max_candies: 0,
            risk_entry_paid: false,
            torrent_heals: vec![],
            pass_reserve: 0,
            pass_reserve_rate: 100,
            low_chance_throws: 0,
            low_chance_below: 0.0,
            safari_walk_steps: Default::default(),
            safari_drain: String::new(),
            safari_exit_tiles: 195,
            full_heals: 0,
            full_heal_at: String::new(),
            full_heal_price: 600,
            full_heal_frames: 900.0,
            rival_name_len: 0,
            rival_name_frames: 92.0,
            rival_print_saving: 170.0,
            early_potions: vec![],
            early_potion_frames: [
                ("bedroom_pc".to_string(), 420.0),
                ("route1_clerk".to_string(), 300.0),
                ("forest_hidden".to_string(), 240.0),
            ]
            .into_iter()
            .collect(),
            early_bag: false,
            viridian_potions: 0,
            tm39_sell: false,
            tm39_sell_frames: 360.0,
            pewter_balls: 0,
            pewter_ball_frames: 150.0,
            route4_magikarp: false,
            mt_moon_heal: false,
            mt_moon_heal_frames: 800,
            early_torrent: EarlyTorrent::default(),
            cut_honest: false,
            cut_hunt_after: "route25-trainers".into(),
            cut_hunt_site: "MAP_ROUTE25".into(),
            cut_hunt_steps: 300,
            cut_teach_at: "bike-redeem".into(),
            cut_teach_frames: 700.0,
            cut_detour_tiles: 712,
            mid_bag: false,
            tackle_only_model: false,
            cut_rehunt: false,
            cut_rehunt_tiles: 108,
            cut_rehunt_balls: 5,
            cut_rehunt_steps: 3000,
            cut_rehunt_site: "MAP_ROUTE24".into(),
            hunt_stop_empty: false,
            cut_box_honest: false,
            route1_rewalk: false,
            played_frames: Default::default(),
            post_fight_frames: Default::default(),
            league_bag_honest: false,
            league_heal_item: "full_restore".into(),
            league_full_heals: 0,
            league_whiteout_money: false,
            league_rebuy: false,
        }
    }
}

impl Params {
    /// Is the structural route variant `name` on?
    pub fn variant(&self, name: &str) -> bool {
        self.route_variants.iter().any(|v| v == name)
    }

    /// Reads the first ```json fenced block of a plan file.
    pub fn from_plan_text(text: &str) -> Result<Params, String> {
        let start = text.find("```json").ok_or("plan has no ```json block")? + "```json".len();
        let rest = &text[start..];
        let end = rest.find("```").ok_or("unterminated ```json block")?;
        let mut p: Params =
            serde_json::from_str(&rest[..end]).map_err(|e| format!("plan-params: {e}"))?;
        for e in &p.early_potions {
            if !p.early_potion_frames.contains_key(e) {
                return Err(format!(
                    "unknown early_potions entry {e} (bedroom_pc, route1_clerk, forest_hidden)"
                ));
            }
        }
        if p.rival_name_len > 1 {
            return Err("rival_name_len is 0 (preset) or 1 (one letter)".into());
        }
        // `route4_magikarp`: the purchase is a `specials` buy (the simulator's one mechanism for it).
        if p.route4_magikarp
            && !p.specials.iter().any(|s| {
                s.kind == "buy"
                    && s.after == "route4"
                    && s.species.iter().any(|x| x == "SPECIES_MAGIKARP")
            })
        {
            p.specials.push(Special {
                after: "route4".into(),
                kind: "buy".into(),
                species: vec!["SPECIES_MAGIKARP".into()],
                level: 5,
                frames: 900,
                cost: 500,
                ..Default::default()
            });
        }
        if !matches!(p.starter_model.as_str(), "random" | "manip") {
            return Err(format!("unknown starter_model {}", p.starter_model));
        }
        p.manip.validate()?;
        Ok(p)
    }
}

/// A rival, gym leader or Giovanni fight, by segment name (the non-League fights `turn_power_boss` prices).
pub fn is_boss(name: &str) -> bool {
    name.starts_with("rival-")
        || matches!(
            name,
            "brock"
                | "misty"
                | "surge"
                | "erika"
                | "koga"
                | "sabrina"
                | "blaine"
                | "giovanni"
                | "hideout-giovanni"
                | "silph-giovanni"
        )
}
