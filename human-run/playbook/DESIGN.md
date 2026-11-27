# Playbook design (power-on to Misty, LeafGreen, Squirtle)

Status: the binding decisions are in `human-run/NEXT.md` (REDESIGN). This file records how they are built
and every assumption made on the way. The phase log is at the end.

## What it is

- `playbook.json`: the plan, data only. Rules of the form "if <observable> then <action>", with tunable
  numbers written as `{"param": "<name>"}` and kept in the top-level `params` map, so the optimiser
  mutates numbers without touching structure.
- `playbook.md`: generated from the JSON by `frlg-human playbook-render`. Never edit it by hand: the
  test `playbook::render::tests::md_is_current` fails when it is stale.
- One engine (`crates/frlg-human/src/playbook/engine.rs`) evaluates the rules. Two executors call it:
  the tier-1 emulator controller (the truth) and the fast simulator (checked against the controller).

## Where the code lives, and why

A module, `crates/frlg-human/src/playbook/`, not a new crate.

- The simulator executor needs `frlg-human`'s battle engine (`battle.rs`: damage, trainer AI,
  status) and its data (`data.rs`, `dex.json`). The emulator executor needs `play/` (walker, menus,
  battle input). Both live in `frlg-human`.
- The controller in `play/` must call the engine. A separate crate would depend on `frlg-human` for the
  battle engine while `frlg-human` depended on it for the engine: a cycle. Moving `battle.rs` and
  `data.rs` out first would be the old-code cleanup, which is a separate task.
- A module keeps the boundary visible anyway: `playbook/` imports only `data::Dex` (static game data:
  move power, species names) in the engine. The executors are the only places that see game state.

## The observation layer (`playbook/obs.rs`, the honesty boundary)

`Obs` is the whole human view at one decision. The engine's functions take `&Obs` and nothing else
about the game. Contents:

| field | why a human sees it |
| --- | --- |
| party: species, level, exact HP / max HP, status, displayed stats, moves with PP | the HP box and the summary screen |
| foe species, level, status | the name box |
| foe HP bar in pixels; rules read only `foe_bar()` (nearest 10 %) and `foe_color()` | the bar; colour thresholds of `GetHPBarLevel` (`decompiled/src/battle_interface.c:2165-2185`: green > 24 px, yellow > 9 px, red from 1 px of 48, `:1844`; at least 1 px while alive, `:2155-2163`) |
| last turn: who moved first, our and the foe's move names, crit dealt/taken, miss dealt/taken, super / not very effective (ours and the foe's) | the battle text |
| turns this foe has been out, our menus answered, balls thrown | the human counts them |
| bag counts, money, owned species | bag, trainer card, Pokédex |
| run timer (seconds since New Game) | the timer |
| starter nature and IVs | known from the reset (the manip tool) |
| trainer ID | read in the bedroom (trainer card) |

Absent by construction: RNG state, damage rolls, the foe's exact HP, the AI's choice, the next
encounter, anything about the future. There is no lookahead: a rule is a pure function of `Obs`.

"Super effective" is also a field now (2026-11-28): it does follow from the move and the species, but the
line on screen is what the human reacts to ("after "super effective" on its move"). Tier 1 reads all
last-turn fields from battle RAM while the turn plays (`play/battle_turn.rs`); the simulator records them in
its battle engine (`battle::TurnFacts`). Journal `2026-11-28-12-00-playbook-controller-battle-text.md`.

## Schema (`playbook/schema.rs`)

- `setup`: the options save (Fast text, scene Off, style Set, L=A, Stereo), the title press time
  (13.68 s after the title fades in), the hardware wild seed (51591) and the starter target.
- `sections[]`, in route order, each ending at a controller checkpoint `until`:
  - `sites`: maps whose wild tables are rendered and answered;
  - `encounters[]`: `{species | "*", when, act}`, `act` one of `run`, `fight {rules}`,
    `catch {ball, max_balls, weaken, throw_below}`. A `catch` applies only while the species is not
    owned ("catch if we don't have one"); an owned species falls through to the next rule;
  - `trainers[]` in route order: `{trainer, optional, fight_if, level, tree, pre, mons[{species, rules}],
    default}`;
  - `hunts[]`: stand in a map's grass for unowned species, up to `max_s` seconds (the Spearow catch);
  - `field[]`: item rules applied at the section end (heals);
  - `resets[]`: `{when, reason}` checked at the section end, keyed to the timer;
  - `target_hp`: the HP band the section should end in (rendered).
- `Rule = {when: Cond, then: Act}`; first match wins.
- `Cond` reads only `Obs`: HP (exact, fraction, Torrent = HP <= max/3), status, foe bar / colour /
  status / level / turns, the foe's last move, moved first, crits, misses, super / not very effective
  (ours and the foe's), bag, owned, timer, level,
  displayed stat, starter IV / nature, PP, trainer.
- `Act`: `move`, `item`, `ball`, `switch`, `run`, `repeat`, `reset`.

## The engine (`playbook/engine.rs`)

- `encounter(section, obs) -> Run | Fight(rules) | Catch(plan)`, once per wild battle.
- `wild_action(decision, obs, mem)`: a catch weakens with its move while the eyeballed bar is above
  `throw_below`, then throws, and runs after `max_balls`.
- `trainer_action(section, trainer, obs, mem)`: the foe species' rules, else the trainer's `default`.
- `fight_trainer`, `field_action`, `reset`, `hunt`.
- `resolve`: an action must be executable from what the human sees (a known move with PP, an item in
  the bag). Otherwise the fallback: **repeat the last move**, then the strongest damaging move with PP,
  then run. A rule list that matches nothing also repeats.
- `BattleMem` is the human's memory of the battle: the last move and the balls thrown.

## Assumptions (labelled; check them when evidence arrives)

1. **Seed 51591 is written, not pressed.** On hardware, Main97's title press at 13.68 s after the fade-in
   gives wild seed 51591 (`video-analysis/main97-target-frame.md`). mGBA reads TM1 62 cycles off at that
   frame (seed 42534) and no cart setting reproduces 2708. So both executors write 51591 into
   `sWildEncounterData.rngState` at the title exit. The human is assumed to hit the press on the attempts
   he continues (the off-timer miss cycle is a separate cost).
2. **The starter target is Main97's fitted TID rule** (`video-analysis/main97-tid-starter.md`): read the ID on
   the trainer card, take the earliest FRAME >= 8110 that is Rash or Mild with SpA >= 30, Spe >= 22,
   HP >= 5, Atk >= 8, Def >= 5; reset at the card on a dead ID (none by FRAME 11807, 4.6 %). The simulator
   draws the TID uniformly (`simx::tid_target`, test `tid_targets_match_the_doc`); the controller uses
   mGBA's own TID through its ball table (one dial, the window `frame_hi - frame_lo` at 1.07 indices a
   frame), so its target is a real one for that emulator, not his.
3. **The walk is the controller's** (the existing walker with `walk_grass_cost` 400, the grass-avoiding
   line of the encounter-seed journal). The playbook has no walking paths; both executors use the same
   route skeleton (the old plan 2013's stage list), and the simulator's walking times are measured from
   played runs of that walker (`calib.json`).
4. **Press probabilities** (`params.title_hit`, `params.ball_hit`, both 0.5): between Main97's bad days
   (34 % of resolved title presses, 34 % of ball presses) and his good ones (90 % and more). A guess;
   the expected hours scale almost inversely with them.
5. **Off-timer clock** (`simx.rs` constants, external claims from his streams): reset to the next title
   press 50.5 s, a miss verdict 10.5 s on average, the menu hold on a hit 17.5 s
   (`main97-frame-check.md`); New Game to the card 46.1 s, the card 2.5 s, 64 stream indices a second at
   the ball (`main97-tid-starter.md`); the stats check 8 s (guess).
6. **Decisions still taken by the old controller code** (not by the playbook): purchases (Pewter and
   Cerulean marts), item pickups (`early_potions`), move learning (`sim::replace_slot` with the plan's
   `keep_moves`), Repel use (`repel_on`), the Magikarp buy, the forest's Antidote pickup, the field
   guard against poison faints, which trainers the walk cannot avoid. The Magikarp buy follows the human's
   review (item 19 of `video-analysis/1122-lgdescent-human-review.md`, "buy it"). The simulator mirrors them
   (`calib.json` `give`, `simx::St::learn`, Mt. Moon under Repel).
7. **Lab rival**: an early-rival battle; losing it continues the game and the script heals the party
   after it (`battle_setup.c:905-915`, `PalletTown_ProfessorOaksLab/scripts.inc:467-468`).

## Executors

### Tier 1 (`play/pbook.rs`, `frlg-human play --playbook human-run/playbook/playbook.json`)

The old controller with the playbook plugged into every decision point it owns:

| decision | where | engine call |
| --- | --- | --- |
| wild encounter: catch / fight / run | `dex::wild_battle` -> `pbook::encounter` | `Engine::encounter` |
| every action menu (moves, items, balls, run) | `battle::turn` -> `battle::pb_turn` | `trainer_action`, `wild_action` |
| heals and the poison walk before a fight | `early::preheal`, before Misty | `field_action` on the trainer's `pre` |
| optional trainers (Rick, Luis, Diana) | `early::pb_optional` | `fight_trainer` |
| route choice `mt-moon-center` | `early::route4_center` | `branch` |
| hunts and grinds | `pbook::stage_done` -> `dex::hunt` | `cond`, then the encounter calls |
| section-end heals and reset rules | `pbook::stage_done` | `field_action`, `reset` |
| wild seed | `early::starter` -> `poke_wild_seed` | setup |
| starter target | `early::starter` (dials 1, the TID window) | setup |

The `Obs` is built from RAM in `pbook::field_obs` and `battle::pb_obs`. A death or a reset rule ends
the attempt (no rollback). Fixed on the way: the wild species is read from `gEnemyParty` (at battle
start `gBattleMons` still holds the last battle: the first run read the rival's Bulbasaur), and a
disabled move shows as unusable (Miguel's Grimer disabled Water Gun and the menu looped for 19 minutes).
The last turn's battle text (who moved first, crits, misses, super / not very effective) is read from battle
RAM on every frame of the turn (`play/battle_turn.rs`). The message box is logged as `battle-text` events,
and each turn gets a `turn-facts` event; `frlg-human play-text-check <dir>` checks one against the other (94
of 94 turns agree on the seed-5 replay, a committed fixture test). One difference is left: the simulator
fills `last` only while the same foe mon is out, tier 1 from the battle's second menu on.

### Simulator (`playbook/simx.rs`, `frlg-human pbsim`)

- Battles: `battle::fight_policy`, a hook added to the battle engine's turn loop: the engine (trainer AI,
  damage, status) plays the foe; every player action comes from the playbook engine through an `Obs`
  built from the simulator's state (the foe's exact HP only becomes the bar; the last turn's crits,
  misses, effectiveness and order come from `battle::TurnFacts`, recorded in `do_move`). A ball or a run leaves the
  fight; a failed throw resumes it with a turn in which only the foe acts.
- Exp after the battle (approximation: the game levels up at each faint, so a level-up move learned
  mid-fight, Bite at 19, comes one fight late in the simulator).
- Time per stage: `calib.json` base (walking, text, fixed intros) + `turn_s` per action menu +
  `wild_s` per wild battle + `throw_s` / `catch_end_s`, measured on played runs (`tools/calib.py`).
- Encounters: seed 51591 fixes the pre-Sammy count (1 on the third Route 1 crossing); after Sammy a
  per-check model at the map's rate (`calib.json` checks, guesses set low by the played runs).
- Starter: the TID procedure and the press probabilities (assumptions 2, 4, 5).

### Fidelity: the simulator's fights against the emulator's (`frlg-human pbfid`, 2026-11-27)

The check the phase-5 results asked for. Method:

- Every battle the controller plays under the playbook now logs its starting state on stderr (`pbstart`,
  `play::pbook::start_dump`: the lead's species, level, exp, HP, status, nature, IVs, EVs, stats, moves with
  PP, held item; the bag, badges, timer), and `battle over` carries the lead's HP.
- Emulator distribution: the played attempts' checkpoints before each fight (`tutorial` for Sammy,
  `pewter-gym` for Liam and Brock, `cerulean` for Misty; runs `pbook-p2-s1..s3`, `p3-s1..s3`, `p4-s4`, `p4-s5`)
  resumed with `--seed` 2000..2059 (30 for Sammy). The seed moves the human's input timing, and the game calls
  `Random()` once per VBlank (`decompiled/src/main.c:411`), so every sample enters the fight on a different
  RNG state: 1074 distinct played fights (p3-sN shares p2-sN's checkpoints up to Brock; duplicates dropped).
- Simulator: each played starting state replayed 1000 times through `simx::play_fight`, the path an attempt
  uses, under the same playbook (`simx::replay_fight`).
- `human-run/playbook/tools/fidelity.py` groups the lines (state x trainer) and checks the simulator's rate
  against the emulator's 95 % Wilson interval.

Result (playbook `p1-misty-opt1`; reproduce with the scratch logs or new ones from the same commands):

| fight | played fights | emulator win | 95 % CI | simulator win, same states | turns emu / sim | Potions emu / sim |
| --- | --- | --- | --- | --- | --- | --- |
| Sammy | 150 | 0.947 | 0.898-0.973 | 0.958 | 7.4 / 7.4 | 0.65 / 0.63 |
| Liam | 300 | 0.987 | 0.966-0.995 | 0.981 | 6.3 / 6.1 | 0.56 / 0.47 |
| Brock | 295 | 0.966 | 0.939-0.981 | 0.981 | 3.9 / 3.9 | 0.18 / 0.11 |
| Misty | 329 | 0.809 | 0.763-0.847 | 0.799 | 18.8 / 18.6 | 6.27 / 6.35 |

Per starting state, 19 of 20 groups hold the simulator inside the emulator's interval (the miss, p3-s1 Misty
0.906 against 0.701-0.894, is the one in twenty a 95 % interval allows). Per-turn checks at Misty agree too:
Water Gun on Staryu 7-9 HP (67 % at 8) in both; Staryu's one Super Potion per fight in both and no Recover
in either (`AI_CV_Heal` scores Recover -8 when the user is faster, `decompiled/data/battle_ai_scripts.s:1395-1399`,
and Staryu's 35 Speed beats Wartortle's 31-32); Staryu's phase 11.8 / 12.0 turns, Starmie's 8.2 / 8.1.

**So the battle engine was not the fault. The mechanism is the state the simulator brought to Misty:**

1. **The Rare Candy.** The controller picks up the Mt. Moon 1F ball at (42, 35)
   (`FLAG_HIDE_MT_MOON_1F_RARE_CANDY`, `decompiled/data/maps/MtMoon_1F/map.json:170`) and eats it after the
   Cerulean Center (`play/early2.rs`, the route plan's `elixirs` candy after `cerulean-heal`; `ITEM3_LEVEL_UP`
   sets the exp to the next level's, `decompiled/src/pokemon.c:4164-4171`). Every played arrival was Lv 18
   after Mt. Moon and Lv 19+ at Misty through it, with Bite. The simulator had no candy: its arrivals were
   Lv 18 unless the 60 s Route 4 grind happened to reach 19, and fought Starmie with Mega Kick
   (75 % accuracy, 4 hits) instead of Bite (super effective, 2-3 hits). Of 260 simulated arrivals (all Lv 17-18, no Bite) 45 % won. calib v2: `candy: 1` at `cerulean` (`StageCal::candy`, `St::candy`).
2. **A Persim Berry the played runs never held** (calib `hold` at `cerulean`; every played Misty start held
   `ITEM_NONE`) and **a Potion top-up to 6 at Cerulean** that the controller does not make (its Cerulean mart buys
   Awakenings, Antidotes and at most one Super Potion; the bags carried the Pewter Potions through). Both removed.
3. A tool bug found on the way: `play::ram::read_mon` always XORed the secure block, but the game holds a party
   mon decrypted for a moment around `GetBoxMonData` (`battle_ram::secure_key` already handled it), so in-battle
   reads gave garbage exp (3747468438). Fixed: the key that makes the checksum hold.

The played "4 of 4 beat Misty" was partly luck: from the same five states the emulator loses Misty 19 % of the
time (0.62 from p3-s2 with 6 Potions, 0.95 from p3-s3 at Lv 21).

Not checked by replay (no played state before them): Route 3 and Mt. Moon trainers, wild battles. The
simulator's arrival states still differ from the played ones in one visible way: its Route 4 hunt and grind
spend Potions the played runs did not (simulated Misty arrivals carry 7.9 Potions on average, with a tail at
2-6; played 6-9).

### Objective (a) (`playbook/compose.rs`, `pbsim --rung WR+20m`)

The old model (plan 2013) without resets gives post-Misty trajectories (split clocks, end, finished);
each Misty-beating playbook attempt is averaged over all of them, shifted to its own Misty time, with the
old reset table at the rung cutting late splits. Expected hours = all wall time / expected successes.
Half honest: the post-Misty part is the old full-knowledge model.

## Phase log
## Phase log

- **Phase 1 (2026-11-27)**: schema, observation struct, engine, unit tests
  (`cargo test -p frlg-human playbook`).
- **Phase 2 (2026-11-27)**: `playbook/render.rs` (the md), `playbook/facts.rs` (damage facts),
  `playbook::validate` (every species / move / item / trainer / map / param name is checked against
  the dex), `frlg-human playbook-render`, the staleness test `render::tests::md_is_current`, and the
  first playbook `p1-misty`, distilled from the old plan 2013 (route skeleton, starter target,
  `fight_until_level`) and Main97's route (`STRATEGY.md` 4: Sammy rule, Torrent Brock, Mega Kick).
- **Phase 3 (2026-11-27)**: the tier-1 executor (above). Played runs `pbook-p2-s1..3` (first playbook
  version): s1 beat Misty at 32:13 (section end; split 31:49); s2 and s3 soft-locked at Miguel (the
  disabled-move bug, fixed). Brock at 13:28 in s1 (Main97's LG PB 14:23).
- **Phase 4 (2026-11-27)**: the simulator executor and `calib.json` v1 (from p2-s1).
- **Controller fixes (2026-11-28)**: the Magikarp salesman soft-lock and the last turn's battle text in
  the `Obs` (journal `2026-11-28-12-00-playbook-controller-battle-text.md`). The seed-5 replay of
  `pbook-p4-s5` now passes the Center and beats Misty (then resets on the 35:00 rule at 40:22).
- **Phase 5 (2026-11-27)**: `pbsim --opt` (coordinate descent with common random numbers), one pass over
  15 parameters on objective (b) (wall seconds per Misty beaten under the 35:00 reset), then hand probes
  of the Misty rules and the grind. Result: `p1-misty-opt1` (below).

- **Phase 6 (2026-11-28)**: fidelity (section "Fidelity" above; calib v2), re-optimisation, and the
  faster Brock-to-Misty line `p2-misty` (calib v3). Journal `2026-11-28-18-00-playbook-fidelity-p2.md`.

## Results (2026-11-28, corrected simulator)

Reproduce: `frlg-human pbsim --n 10000 --seed 21 --rung WR+20m` (the committed playbook and calib; the other
rows with `--playbook` / `--calib` / `--set` as listed in the journal).

| | p1-misty-opt1, calib v1 (old sim) | p1-misty-opt1, calib v2 (fixed sim) | p1 structure re-optimised (v2) | **p2-misty, calib v3** | played p2-misty (`pbook-p5c-s11..16`) | Main97 |
| --- | --- | --- | --- | --- | --- | --- |
| P(death before Misty) | 64.0 % | 40.2 % | 26.4 % | **17.4 %** | 1 of 6 seeds (the lab rival, s15) | |
| of which Misty | 49.7 % | 25.8 % | 12.4 % | **4.3 %** | 0 of 5 | |
| Misty beaten | 16.8 % | 37.0 % | 73.5 % | **82.6 %** | 5 of 5 that reached her | |
| time at Misty p10 / p50 / p90 | 32:11 / 35:09 / 37:10 | 31:22 / 32:52 / 34:36 | 29:37 / 30:54 / 32:14 | **29:30 / 30:43 / 32:04** | 27:53, 28:50, 28:53, 29:51, 33:36 | 27:43 (LG PB) |
| Brock to Misty (section ends) | 19-21 min | 19:00 (p50) | | 17:17 (p50) | 14:21, 15:24, 15:53, 16:31, 20:13 | 13:20 |
| (b) wall s per Misty beaten | 13 664 | 6 191 | 2 908 | **2 585** | | |
| (a) EHT at WR+20m | 1138 h | 558.7 h | 193.7 h | **176.6 h** (88 successes / 10 000) | | |

What changed in `p2-misty` (optimiser: `pbsim --opt`, n 4000, seed 31, two passes):
- **Mega Kick on Staryu** (`staryu_kick_from_level` 99 -> 19): a 2-hit kick instead of 9 Water Guns and the
  Super Potion. Played Misty fights went from 10-20 turns to 3-12. The largest single gain (+24 points of
  Misty beaten in the simulator).
- **The hidden Cerulean Rare Candy** (`cerulean_hidden_candy` 1, a new controller decision): (18, 7),
  `FLAG_HIDDEN_ITEM_CERULEAN_CITY_RARE_CANDY` (`decompiled/data/maps/CeruleanCity/map.json:389-395`), 76 tiles
  of detour (28 s measured), eaten with the Mt. Moon candy: Lv 20 at Misty, Bite guaranteed, no grind.
  Without it the optimiser keeps the grind (`grind_if_level_le` 17).
- **No Route 4 grind, no Spearow hunt** (Main97: no grind; Spearow when it appears, `STRATEGY.md` 4-5): the
  hunt and grind cost 60-90 s and Potions. Cost: Spearow owned at Misty 23 % (was 53 %); the Farfetch'd trade
  (`decompiled/src/data/ingame_trades.h:66-80`) then needs a Spearow after Misty (assumption: one is caught
  later; the old post-Misty model does not price it).
- **No wild fights** (`wild_fight_above` 1.1: run from everything that is not a catch).
- **Robby optional** (controller `early::pb_skips`; `forced-audit.md`: Mt. Moon forces only the B2F Rocket
  and Miguel). The optimiser fights him at Lv <= 15, i.e. almost always: skipping him saves about 40 s but
  without his exp the carry reaches Cerulean at Lv 17 and Misty without Bite even with both candies (played
  `pbook-p5a-s4`: Lv 18, Water Gun on Staryu, Mega Kick on Starmie, death).
- Not changed by the optimiser: the Mt. Moon Center (`center_below` 1), the Misty Potion threshold 0.5,
  the resets (`misty_reset_s` 2200, `brock_reset_s` 1060, neither binds).

Remaining gap to Main97 after Brock (played 14:21-16:31 on four seeds, 20:13 on s11, against 13:20): Route 3's three forced bug catchers
and the Spearow catch (about 5 min to the Mt. Moon Center), the Center stop, Mt. Moon's three fights, the
Cerulean Center and marts. The simulator's Liam death rate rose to 7.6 % with no wild fights (less exp
before Pewter): the next optimisation should let Route 1-2 fights back in per level.

## Results (2026-11-27, playbook `p1-misty-opt1`, `calib.json` v1)

Reproduce: `frlg-human pbsim --n 10000 --seed 21 [--set misty_reset_s=3000] --rung WR+20m`.

**(b) power-on to Misty** (simulator, 10 000 attempts; times are the run timer at the end of the Misty
section, after the TM03 text):

| | playbook (sim) | played tier 1 (`pbook-*`) | Main97 |
| --- | --- | --- | --- |
| P(death before Misty) | 64.0 % (Brock 6.0, Liam 2.9, Sammy 3.1, Misty 49.7 of all attempts) | 0 of 5 independent seeds (3 controller soft-locks, now 2 fixed) | Brock-split survival 75 % on a good day, 17 % on a bad one; Misty deaths common (STRATEGY 2, 7) |
| P(reset at Misty, > 35:00) | 19.1 % | 1 of 5 (41:37, an older playbook's grind) | |
| Misty beaten | 16.8 % of attempts | 4 of 5 seeds (30:02, 32:13, 32:13, 41:37) | |
| time at Misty, all survivors (no reset) | p10 32:11, p50 35:09, p90 37:10 | 30:02 (s4), 32:13 (s1, s2) | 27:43 (LG PB), 28:01 (WR) |
| Brock section end | p50 13:56 (p10 13:20) | 13:28 (s1), 13:08 (s2), 13:25 (s3), 13:56 (s4) | 14:23 (LG PB), 14:40 (WR) |
| wall time per Misty beaten (starter resets included) | 13 664 s = 3.8 h | | |

**(a) the playbook to Misty, then the old model** (plan 2013, its WR+20m reset table): **EHT 1138 h**
at the playbook's 35:00 Misty reset (1304 h with no Misty reset, 1571 h at 33:00). The old model alone
was 509-519 h at WR+20m (plans 1965 / 2012). Only about 7 expected successes per 10 000 paired attempts:
the old model's post-Misty part finishes 81 of 1 422 trajectories, so this number is noisy and mostly
the old model's.

**Reading.**
- The route is fast to Brock (13:20-13:56 against Main97's 14:23) and slow after it: Brock to Misty
  takes the playbook 19-21 min against his 13:20. The time goes to Route 3's three bug catchers and Mt.
  Moon's three fights (about 6 min of menus), the Spearow hunt and the exp grind on Route 4 (Bite at
  Lv 19 before Misty), and the Center stop. His route reaches Misty without a grind.
- **The simulator is too deadly against the played runs**: P(survive to Misty) 36 % in the simulator,
  4 of 4 played seeds that reached Misty beat her (P = 1.7 % if the simulator were right). Most of the gap
  is Misty herself (58 % of the simulated arrivals die; every played Misty fight was won, with Bite and
  4-7 Potions). Not resolved: the next check is to replay the four played Misty fights' starting states
  in `battle::fight_policy` and compare the death rate per state.
- Simulated pace is about 3 min slower than played at Misty (the simulator grinds 60 s of walking on
  Route 4 at Lv 18; the played s4 was Lv 19 and skipped it). Section ends before Mt. Moon agree within
  about 30 s.

## Open (next steps)

1. Done 2026-11-28 (fidelity, above): per-fight replays agree; the arrival state was wrong. Not replayed
   yet: Route 3 / Mt. Moon trainers and wild battles (no played checkpoint right before them; the `pbstart`
   dumps of new played runs give them). The p3-s1 Misty group sits just outside its interval.
2. Brock to Misty: done in part (`p2-misty`, results above). Next: the Mt. Moon Center (`center_below`
   probes lost in the simulator, but played runs arrive with 10 Potions), Route 1-2 wild fights back for
   Liam, a Misty Potion rule on the observed foe move (the new battle text), the Spearow after Misty.
3. Done: Spearow caught on Route 3 or 4 when it appears, no hunt (23 % owned at Misty).
3a. The lab rival: played `pbook-p5c-s15` "blacked out in TRAINER_RIVAL_OAKS_LAB_BULBASAUR" and the
   controller ended the attempt, while the simulator continues (assumption 7, `battle_setup.c:905-915`).
   One of the two is wrong; check the controller's early-rival handling.
4. Tier-1 gaps: mGBA's TID differs from his. Done 2026-11-28: the last turn's battle text (moved first,
   crits, misses, super / not very effective) is read from RAM and filled by the simulator. No rule uses
   it yet; the simulator and tier 1 differ only on `last` right after a send-out. The Magikarp
   salesman soft-lock is fixed (`settle` mashed A on an unheld field beside him; regression case
   `pbook-p4s5-route3-center`).
5. Optimiser: two passes, more attempts per candidate (objective noise is about 10 %), the reset rules
   on objective (a) once the post-Misty model is better than the old one.


## Damage facts (`playbook/facts.rs`)

- The population is every accepted starter: the setup's natures times every IV of the stat in question
  from its minimum to 31, at the trainer plan's `level`, no EVs, the badges of earlier sections
  (Boulder: Atk x1.1).
- A fact is the number of hits that *always* knocks the foe out: min roll (85 %), no crit. "2 hits;
  OHKO if SpA >= 27" means the OHKO is guaranteed from that displayed stat. The threshold is on the
  displayed stat, so it already includes EVs and stays true later. When every accepted starter
  gets the same count, the condition is left out.
- A rule whose condition requires Torrent gets the fact in Torrent (x1.5 Water power at HP <= 1/3).
- Speed: "outspeeds", "outspeeds if Spe >= n", "slower", or nothing on a possible tie.
- Not yet: KO probabilities (a 2-hit fact can still OHKO on a high roll), crits, accuracy beyond a
  note. The facts are for the human; the executors simulate the real fight.
