# Playbook design (power-on to Misty, LeafGreen, Squirtle)

Status: the binding decisions are in `human-run/NEXT.md` (REDESIGN). This file records how they are built
and every assumption made on the way. The phase log is at the end.

## What it is

- `playbook.json`: the plan, data only. Rules of the form "if <observable> then <action>", with tunable
  numbers written as `{"param": "<name>"}` and kept in the top-level `params` map, so the optimiser
  mutates numbers without touching structure.
- `playbook.md`: generated from the JSON by `frlg-human playbook-render`, with its companion
  `playbook-notes.md` (the why). Never edit either by hand: the test
  `playbook::render::tests::md_is_current` fails when one is stale. How it is rendered: "The renderer" below.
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
    `catch {ball, max_balls, weaken, throw_below, rules}`. A `catch` applies only while the species is not
    owned ("catch if we don't have one"); an owned species falls through to the next rule. The catch's own
    `rules` are checked first at every menu (the in-catch Potion);
  - `trainers[]` in route order: `{trainer, optional, fight_if, level, tree, pre, mons[{species, rules}],
    default}`;
  - `hunts[]`: stand in a map's grass for unowned species, up to `max_s` seconds (the Spearow catch), after
    the field rules `pre` (a Potion first); a zero budget skips the hunt;
  - `field[]`: item rules applied at the section end (heals);
  - `resets[]`: `{when, reason}` checked at the section end, keyed to the timer;
  - `target_hp`: the HP band the section should end in (rendered).
- `Rule = {when: Cond, then: Act}`; first match wins.
- `Cond` reads only `Obs`: HP (exact, fraction, Torrent = HP <= max/3), status, foe bar / colour /
  status / level / turns, the foe's last move, moved first, crits, misses, super / not very effective
  (ours and the foe's), bag, owned, timer, level,
  displayed stat, starter IV / nature, PP, trainer, `lost` (a trainer lost to without a blackout: the
  lab rival; `Obs::lost`).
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
7. **Lab rival** (settled from the decomp 2026-11-28, both executors agree): the lab script fights
   `trainerbattle_earlyrival TRAINER_RIVAL_OAKS_LAB_*, RIVAL_BATTLE_TUTORIAL`
   (`decompiled/data/maps/PalletTown_ProfessorOaksLab/scripts.inc:333,386,442`). `RIVAL_BATTLE_TUTORIAL` is 3
   and includes `RIVAL_BATTLE_HEAL_AFTER` (1) (`decompiled/include/constants/battle.h:72-73`), so on a loss
   `CB2_EndTrainerBattle` heals the party and returns to the script instead of `CB2_WhiteOut`
   (`decompiled/src/battle_setup.c:905-915`); the battle prints no white-out text and pays no prize money
   (`battle_main.c:3781-3787`, `BattleScript_RivalBattleLost`), and the script's `EndRivalBattle` heals again
   (`scripts.inc:467-468`). A loss costs the rival's exp (his Bulbasaur never fainted) and his prize money.
   The tier-1 controller ended the attempt there (played `pbook-p5c-s15`); it now records the loss
   (`fallback_battle::battle_inner`, `PbRun::lost`) and goes on: the replay of seed 15 lost, was healed and
   walked Route 1 at 20/20 HP. Whether to go on is the reset rule `lost` x `lab_loss_reset_s` (results below:
   reset).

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
  `wild_s` per wild battle + `throw_s` / `catch_end_s`, measured on played runs (`tools/calib.py`). A wild battle
  run from on its first menu costs `run_battle_s` (8.7 s, calib v5, fitted on 13 played Route 4 hunts; it was
  `wild_s + turn_s` = 19 s). A hunt adds `hunt_detour_s` (the walk to its grass and back: Route 4 8 s; calib v4).
- Wild mons draw six independent IVs (was one value repeated, a bug: `[rng.below(32); 6]`).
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

### Fidelity on Route 3, Mt. Moon and the wild battles (2026-11-28, playbook `p3-misty`)

Same method, with the final playbook. Ten attempts played from power-on (`pbsp-p3-s41..50`, all ten beat
Misty), then each resumed with seeds 2000-2011 from three checkpoints: `pewter-mart` (Route 3: Colton, Greg,
James and the Route 3 grass), `mt-moon-pc` (Robby, the B2F Rocket, Miguel) and `miguel` (the Mega Kick tutor,
the Route 4 Spearow hunt, the walk to Cerulean). 360 resumes, 1150 distinct played battles. `pbfid --wild`
now replays wild battles too (`simx::replay_wild`: the played species, level and starting state, the foe's IVs
drawn as `CreateMon` draws them); `fidelity.py` adds the catch rate and balls for those lines. The old man's
scripted Weedle (`BATTLE_TYPE_OLD_MAN_TUTORIAL`, `battle_script_commands.c:9485-9490`) is skipped.

| fight (pooled over the 10 states) | played | emulator | 95 % CI | simulator | turns emu / sim | Potions emu / sim |
| --- | --- | --- | --- | --- | --- | --- |
| Colton | 119 | win 1.000 | 0.969-1.000 | 0.999 | 8.1 / 8.2 | 0.47 / 0.46 |
| Greg | 118 | win 1.000 | 0.968-1.000 | 1.000 | 7.1 / 7.1 | 0.65 / 0.62 |
| James | 120 | win 1.000 | 0.969-1.000 | 1.000 | 3.5 / 3.5 | 0.26 / 0.28 |
| Robby | 119 | win 1.000 | 0.969-1.000 | 1.000 | 5.4 / 5.3 | 0.00 / 0.00 |
| Rocket Grunt | 120 | win 1.000 | 0.969-1.000 | 1.000 | 4.0 / 4.0 | 0.01 / 0.02 |
| Miguel | 120 | win 0.992 | 0.954-0.999 | 0.998 | 7.2 / 7.1 | 0.54 / 0.42 |
| wild Spearow, Route 4 (catch) | 127 | caught 0.945 | 0.891-0.973 | 0.934 | balls 1.06 / 1.10 | 0.46 / 0.49 |
| wild, run from (Route 3, Route 4, to Cerulean) | 307 | survived 1.000 | 0.988-1.000 | 1.000 | | |

Per starting state, 59 of 60 trainer groups hold the simulator inside the emulator's interval; the miss is
`pbsp-p3-s44` Miguel, one death in 12 (0.917, 0.646-0.985) against the simulator's 0.996: Koffing took the
Wartortle from 18/48 HP in one turn (a crit plus a poison tick is the likely combination; the dead attempt's
battle text is cut back with its event file), with the in-battle Potion threshold of 30 % not yet reached. One
in sixty outside a 95 % interval is within chance; pooled, Miguel is inside. Every wild group is inside, catch
rate included. Nothing to fix in the battle engine.

Found on the way (time, not fights): in 15 of the 120 Route 3 resumes (12.5 %, and in one of the ten played
attempts) the controller's walker avoids Lass Robin's sight line at Route 3 (40, 9) (`TRAINER_LASS_ROBIN`, `decompiled/data/scripts/trainers.inc:85-86`,
`Route3/map.json:54`) by walking about 600 tiles
to the Route 4 Center instead of 77 ("detour ... walked 603 tiles, shortest legal 77 when planned (10
re-plans)"), with wild battles on the way: the Route 3 stage takes 466 s instead of 308 s (mean +158 s, +20 s
per attempt). The Rattata, Caterpie, Metapod, Kakuna, Weedle and Pikachu logged in section route3 are not in
Route 3's LeafGreen table (`wild_encounters.json`): they were met on that detour. **Corrected 2026-11-29**: it
was not a sight-line detour but a field-poison whiteout after the Robin wait (the carry fainted from poison, woke
in the player's house in Pallet and walked back through Route 2 and the forest); fixed in phase 8 ("Gap to
Main97", Fixes 1).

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
- **Phase 7 (2026-11-28)**: `p3-misty`: Spearow required (catch rules, the Route 4 hunt with a Potion first,
  a reset without one, in a new section `route4`), the lab loss settled from the decomp and handled by both
  executors (`Cond::Lost`), Liam (the lab reset and a Potion threshold), fidelity on Route 3, Mt. Moon and the
  wild battles (`pbfid --wild`), calib v4 (hunt detours) and v5 (`run_battle_s`). Journal
  `2026-11-28-23-00-playbook-spearow-lab-liam.md`.
- **Phase 8 (2026-11-29)**: `p4-misty`: the gap table against Main97's WR VOD (below), the field-poison
  whiteout that had been logged as a "Robin detour", the lab battle under the playbook (Tail Whip), Route 3
  Potion thresholds. Journal `2026-11-29-10-00-playbook-gap-main97.md`.

- **Phase 9 (2026-11-29)**: `p5-misty`: Main97's Torrent and HP management from the videos
  (`video-analysis/main97-torrent.md`), Torrent damage facts and each foe's worst hit in `playbook.md`, per-fight
  heal params (Route 3 end, Mt. Moon, Rocket, Miguel, Brock), stall and Center-skip rules optimised (the simulator
  rejects them at our level), the Cerulean mart moved to Pewter, calib v6 / v7 (mart, lab). Journal
  `2026-11-29-14-00-playbook-torrent.md`.

- **Phase 10 (2026-11-29)**: `p6-misty`: the exp audit against Main97 (the level gap is one Route 1 fight, 14 exp short of Water Gun at Brock's end), the seed's Route 1 encounter fought, the forest-exit poison cure, early heals re-optimised; simulator fixes (wild levels, `wild_turn_s`, calib v8), `pbsim --fights`; the Torrent levers re-run (the Center skip still loses). Journal `2026-11-29-18-00-playbook-exp-audit.md`.

- **Phase 11 (2026-11-30)**: `p7-misty`: Main97's Spearow from the videos (Route 3 middle grass right after James), the wild LCG in the simulator (exact rate tests, played indices, calib v9; `tools/hunt_lcg.py`), the Route 3 hunt after James with an 18-HP gate (sim tie, played -23 s at Misty's start), Sammy rules (Tail Whip at Lv 6, Potions), the Route 3 Torrent package priced and rejected; 16 played seeds, paired -43 s. Journal `2026-11-30-10-00-playbook-spearow-hunt.md`.

- **Phase 12 (2026-12-01)**: `p8-misty`: Sammy / Liam / Brock fidelity at scale (2016 emulator resumes): four battle-engine fixes (Bind is a hit, Defense Curl has no viability script, no end-of-turn tick on the winning turn, the AI's tie-break list), the forest Potion given after Sammy (calib v10), field rules fall through a rule that cannot act; the Potion budget priced (TM39 sale, Awakenings, pickups) and `p8-misty` played on 16 seeds: 16 of 16 beat Misty, but +92 s paired. Journal `2026-12-01-10-00-playbook-potion-budget.md`.

- **Phase 13 (2026-12-02)**: `p9-misty` (TM39 sold, Potions to 12, p7's thresholds), an optimiser pass over the four Potion thresholds on each objective (`pbsim --opt --by-b`), the Pareto table, and the exchange rate between a second at Misty and a point of death (`pbsim --exchange`): (b) 26 s, (a) at WR+20m about 1 s, the candidates' own trade about 12 s; no candidate wins both. Played 16 seeds (14 beat Misty, the same two deaths as p7). Journal `2026-12-02-10-00-playbook-p9-pareto.md`.

## p9, the Pareto table, and why (a) and (b) disagree (phase 13, 2026-12-02, `p9-misty`)

**Candidate `p9-misty`** (`playbook/p9-misty.json`, rendered `p9-misty.md`; DESIGN Open 000000): sell TM39 at the Pewter
mart (¥1500: price 3000 in `decompiled/src/data/items.json`, sold at half, `item_menu.c:1933`), top the Potions up to 12
(price 300), no forest item ball, p7's in-battle thresholds (Sammy 30 %, Brock 40 %, Misty 50 %, Route 3 20 %). The
money: ¥4808 at the mart (phase 12), +1500 = 6308; the worst case (no Potion carried in) spends 12 x 300 + 4 Repels x 350
+ 3 Awakenings x 250 + 2 Antidotes x 100 = 5950 and leaves 358, +360 on Route 3 = 718 >= the Magikarp's
`MAGIKARP_PRICE` 500 (`data/maps/Route4_PokemonCenter_1F/scripts.inc:1`). Played: the Magikarp was bought in 14 of 14
p9 attempts (p7: 3 of 14, p8: 12 of 16).

**Optimiser pass** (`pbsim --opt`, n 4000, seed 31, bag fixed, axes Sammy 0.2/0.3/0.4, Brock 0.3/0.4/0.5, Misty
0.4/0.5/0.6, Route 3 0.1/0.2/0.3, two passes; `--by-b` is new: descend on (b), print both):
- on (b): Sammy 0.4, Brock 0.4, Misty 0.6, Route 3 0.2 (`p9b`): 2 394 -> 2 387, inside the noise.
- on (a): Sammy 0.2, Brock 0.3, Misty 0.4, Route 3 0.1 (`p9a`): 180 -> 169 h with **deaths 5.4 -> 14.7 %**. (a) buys
  seconds with deaths at any price, the clearest sign of the exchange rate below.

**Pareto table** (simulator n 10 000, seeds 21 and 41, the same binary; played from power-on, seeds 81-96):

| | p7-misty | **p9-misty** | p9b (opt on b) | p9a (opt on a) | p8-misty |
| --- | --- | --- | --- | --- | --- |
| bag | 10 Potions, keep TM39 | TM39 sold, 12 | TM39 sold, 12 | TM39 sold, 12 | TM39 sold, 13, forest ball |
| thresholds Sammy / Brock / Misty / Route 3 | .3 / .4 / .5 / .2 | .3 / .4 / .5 / .2 | .4 / .4 / .6 / .2 | .2 / .3 / .4 / .1 | .4 / .5 / .6 / .2 |
| (a) EHT at WR+20m, seed 21 / 41 | **192.2 / 190.8 h** | 201.3 / 205.9 | 206.1 / 215.1 | 193.9 / - | 219.1 / 238.8 |
| (a) EHT at WR+40m, seed 21 / 41 | 37.4 / 40.5 | 37.4 / 40.5 | 37.4 / 40.6 | 38.3 / - | 37.5 / 40.7 |
| (b) wall s per Misty, seed 21 / 41 | 2 410 / 2 408 | 2 392 / 2 392 | 2 387 / 2 388 | 2 573 / - | **2 383 / 2 379** |
| sim deaths | 6.3 / 6.5 % | 5.0 / 5.3 % | 4.3 / 4.6 % | 14.5 % | **3.0 / 3.0 %** |
| sim Misty p50 | **30:42** | 30:57 | 31:05 | 30:36 | 31:23 |
| played Misty battle end, median (mean) | **28:37** (28:57) | 29:32 (29:37) | | | 29:48 (29:57) |
| played deaths | 2 of 16 (s81 Sammy, s92 Brock) | 2 of 16 (the same two) | | | **0 of 16** |
| played paired against p7 (14 seeds), median / mean | | +5.5 / +39.6 s (sd 82) | | | +91.7 / +63.1 s (sd 99) |
| played paired against p8 (14 seeds) | | -19.3 / -23.5 s (sd 99) | | | |

p9 sits strictly between p7 and p8 on every row: **no candidate wins both objectives at WR+20m.** p7 wins (a) on both
seeds (also after charging it the Magikarp, below), p8 wins (b) on both. p9a is not a candidate: it ties p7 on (a)
with 14.5 % deaths. At WR+40m (a) is flat (37.4-37.5 h, 40.5-40.7 h: inside 0.5 %), so there p8 wins (b) and ties (a).

Played p9 is identical to p7 up to the Pewter mart (same thresholds, same seeds: Brock ends on the same frame, the two
deaths are the same), so the played p7-p9 gap is only what the bag changes: mart +7 s (the sale), Route 3 +7, the Mt.
Moon Center +12 (the Magikarp), Misty +14 (6 menus against 5: the extra Potions are used). The played spread after
the mart (sd 82-99 s paired) comes from the encounter LCG: the Magikarp and the sale change the frames, so the hunts
differ; 14 pairs give a standard error of about 22-26 s on a mean, so the played clock cannot separate p9 from either.
`play-verify` passes on `pbp9-p9-s84` and `s94` (17 checkpoints each).

**The Magikarp correction for p7.** The old post-Misty model already owns the Route 4 Magikarp (NEXT.md R3: "dropping it
+1415 h"), so (a) charges nothing when p7 skips it (11 of 14 played). Charged its 6.3 s at Misty (calib v10), p7 is
196 / 197 h on (a) and 2 416 / 2 414 on (b): p7 still wins (a) by 3-5 % (p9 201.3 / 205.9), the order does not change.

**Why (a) and (b) disagree: the exchange rate** (`pbsim --rung WR+20m --exchange`, `compose::exchange`): d(objective)/dt
from shifting every Misty beater's clock and wall by +-10 s, and the cost of one point of death from moving 1 % of all
attempts from "beat Misty" to "died in Misty's battle" (the wall up to Misty stays, the post-Misty wall and successes
go).

| | a second at Misty costs | a point of death costs | so 1 pp of death = |
| --- | --- | --- | --- |
| (b) wall s per Misty | +1.00 s | +25-27 s | **25-27 s at Misty** |
| (a) at WR+20m | +0.31 to +0.63 % of EHT (seed 21: 0.33, seed 41: 0.50-0.63) | +0.37 to +0.44 % | **0.6-1.4 s at Misty** |
| (a) at WR+40m | +0.024 to +0.036 % | +0.36 to +0.43 % | 10-18 s |

The candidates lie on one line: p8 against p7 is +41 s (sim Misty p50) for -3.3 pp of deaths, p9 +15 s for -1.3 pp,
p9b +23 s for -2.0 pp, p8 against p9 +26 s for -2.0 pp: **about 12-13 s per point of death in every pair.** So the
choice is one number: if a point of pre-Misty death is worth more than about 12 s at Misty, p8; if less, p7. p9 is on
the frontier but optimal only at about that rate; it is never the unique optimum.

Why the two rates are 20-40x apart:
- (b) counts a Misty beater as the unit of success. One point of death loses 1/92 of the successes: 2 400 / 0.92 / 100
  = 26 s. A second at Misty is a second.
- (a) counts a sub-WR+20m finish. The post-Misty part is 65 % of all wall time (p7 seed 21: 17 490 h of wall per 10 000
  attempts, 6 081 h of it before Misty), and only about 1 % of the Misty beaters finish under the target. A death at
  Misty loses only its pre-Misty wall and frees the post-Misty wall it would have spent; what it costs is the 1 %
  chance, so about 0.4 % of EHT. A second at Misty, by contrast, moves **every** Misty beater's finish towards the
  target edge: the sub-target finishes are the tail of about 100 old trajectories (103 of 20 000 finish, seed 21; 98,
  seed 41), and each second pushes 0.3-0.6 % of them over. That slope is set by the old full-knowledge model's
  post-Misty spread and its reset table, not by anything before Misty, and it doubles between the two seeds (the tail
  is ~100 trajectories): (a)'s rate is the noisier one.
- At a looser rung (WR+40m) the tail is fatter and a second matters less (0.03 %/s), so (a)'s rate moves to 10-18 s,
  next to the 12-13 s break-even: the Potion question is then a tie on (a).

Reading for the human: (a) at WR+20m prices pre-Misty deaths as almost free, because under the old model's post-Misty
play an attempt that beats Misty is itself worth only ~1 % of a success; its own optimum runs to 14.5 % deaths. (b)
prices a Misty beater as the goal. Which one governs is the human's call (NEXT.md); the evidence is that it is one
exchange rate, about 12 s per point, against which (a) says 1 s and (b) says 26 s.

## Sammy / Brock fidelity and the Potion budget (phase 12, 2026-12-01, `p8-misty`)

**Fidelity, phase 6's method at scale.** The played `tutorial` states of 32 p6/p7 attempts and the `pewter-gym` states of
52 (p6, p7 and the `pbhunt-b7` / `t7` arms) resumed with seeds 2000-2023, 2016 emulator fights; each replayed 400 times
by `pbfid` under the playbook it was played with. Pooled (expected deaths = sum of the simulator's per-state rates):

| | emulator deaths | simulator, p7 binary | + Bind | + Defense Curl | + no tick on the winning turn |
| --- | --- | --- | --- | --- | --- |
| Sammy (768) | 21 | 30.1 | 30.1 | 30.1 | **25.0** (HP after a win: emu - sim +1.38 -> +0.07) |
| Liam (1248) | 9 | 12.2 | 12.2 | 12.2 | 12.2 |
| Brock (1239) | 69 | (lower) | 50.3 (P 0.001) | 62.7 | **61.3** (P 0.13; HP after a win +1.06 -> +0.12) |

The four mechanisms (`crates/frlg-human/src/battle.rs`):
1. **Bind was a status move.** `EFFECT_TRAP` is a 15-power hit plus `MOVE_EFFECT_WRAP` (`BattleScript_EffectTrap`,
   `decompiled/data/battle_scripts_1.s:829-836`); the engine played it through the status-only path (no damage). The
   wrap counter (3-6, `battle_script_commands.c:2490`) is decremented before the tick (`battle_util.c:872-889`): 2-5
   ticks, not 3-6. `AI_CBM_CantEscape` is Mean Look's (`battle_ai_scripts.s:161,434-436`), so Bind stays a candidate
   on a wrapped target; a wrap ends when its user leaves (`battle_main.c:2375-2376,2450-2451`). Mean Look is now its own
   no-damage escape prevention. Test `bind_hits_and_wraps_two_to_five_ticks`.
2. **Defense Curl had Defense Up's viability script.** `MOVE_DEFENSE_CURL` is `EFFECT_DEFENSE_CURL`
   (`src/data/battle_moves.h:1448`), which `AI_CheckViability` does not list (`battle_ai_scripts.s:660` jumps to
   `AI_CV_DefenseUp` for `EFFECT_DEFENSE_UP` only): Brock's Geodude ties it with Tackle. Emulator: our HP dropped on
   547 of 1110 turn-1 menus (49 %); the simulator's Geodude Tackled 34 % of the time. The low-HP Brock entries die on
   that Tackle (12 HP -> 6, Lv 11 at 8/31, Onix's Rock Tomb), which is why the gap sat in the Torrent and 40 % arms.
   Liam's trainer has `AI_SCRIPT_CHECK_BAD_MOVE` only (`trainers.h:1422`): unaffected.
3. **No end-of-turn effects on the winning turn.** After each action `HandleAction_TryFinish` runs
   `HandleFaintedMonActions`, whose `checkteamslost` sets `B_OUTCOME_WON` (`battle_main.c:4433-4439`,
   `battle_script_commands.c:3385-3413`); `BattleTurnPassed` runs `DoBattlerEndTurnEffects` only while the outcome is 0
   (`battle_main.c:2953-2963`). The simulator ticked Sammy's poison (and Onix's wrap) after the last faint.
4. The AI's tie-break list is built as `BattleAI_ChooseMoveOrAction` builds it (`battle_ai_script_commands.c:389-408`:
   a new best at slot >= 1 enters the list twice).

Arrival state: calib v10 gives the forest's hidden Potion (3, 22) after Sammy (the controller picks it up after his
fight); the simulator's Sammy had one Potion more than the played ones. Open: the seed's Route 1 fight ends 1.0 HP
lower in the emulator (40 played, SE 0.57, 3.9 against 3.6 turns), not explained.

**So the played Sammy and Brock deaths were not a fight-fidelity gap at p7's rules** (p7 per state: Sammy 6 played
against 7.0, Brock 3 against 4.5); the old simulator was lenient on Brock at low HP only, where the b7 / t7 arms lived.
On the corrected simulator p7 is (b) 2 410 s per Misty, deaths 6.3 % (Sammy 1.3, Liam 0.4, Brock 0.9, Misty 3.1 %),
(a) 192.2 h.

**Field rules fall through** (the coordinator's find): a matching field rule that cannot act (an item not in the bag,
a poison walk already at its target, e.g. Liam's "poisoned: walk to 99 HP", the off switch) ended the list, hiding the
Antidote and Potion after it (`Engine::field_action`; the simplifier keeps such rules only behind an action that
always acts). No played or simulated p4-p7 attempt reached Liam or Brock poisoned (the forest-exit cure), so no number
moves.

**The money** (`decompiled/src/data/items.json` prices, sold at half `item_menu.c:1933`; prize = 4 x last mon's level x
class value, `battle_script_commands.c:5373`, `battle_main.c:451-482`): ¥3000 at New Game, +80 rival, +108 Sammy, +220
Liam, +1400 Brock = **¥4808 at the Pewter mart** (`PewterCity_Mart/scripts.inc:24-33`), +360 Colton / Greg / James
before the Route 4 Magikarp (¥500, human review item 19). p7's list (4 Repels 1400, Potions to 10, 3 Awakenings 750,
Antidotes to 2) leaves ¥58-208: the Magikarp was skipped for money in 11 of 14 played p7 attempts (about 8 s each, so p7's
played times are about 6 s flattered).

| option (priced on paired played resumes, same seed: the field frames of the stage) | cost | Potions | sim (b), n 10 000 seed 21 |
| --- | --- | --- | --- |
| p7 | | 10 at Pewter | 2 410 |
| sell TM39 (¥1500), Potions to 12 / 13 | +7.3 s at the mart + 6.3 s (the Magikarp is now paid, 11/14 x 8 s) | +2 / +3 | 2 392 / **2 383** |
| no Awakenings, Potions to 12 | -2.5 s, but owes the Awakenings after Misty (a Cerulean mart visit, about 22 s, not priced) | +2 | 2 375 |
| forest item ball (21, 34), before Sammy | +8.7 s | +1 before Brock | 2 407 |
| forest item ball (49, 60) | +13.1 s | +1 | 2 412 |
| Mt. Moon 1F ball (26, 32) | +11.9 s | +1 | 2 404 |
| TM39 + 13 + ball (21, 34) | | | **2 379** |
| fewer Repels / Poké Balls | Mt. Moon needs all 4 Repels (each 100 steps, all used by B2F); no balls are bought | | not run |

Then `pbsim --opt` (n 4000, seed 31) on Potion thresholds: Sammy 0.3 -> 0.4, Brock 0.4 -> 0.5, Misty 0.5 -> 0.6 (each
-2 to -5 s, inside the noise). That is `p8-misty`.

**Results** (simulator n 10 000 seed 21 on the corrected binary for every column; played from power-on, seeds 81-96):

| | p7-misty | TM39 + 13 | + ball, p7 thresholds | **p8-misty** (+ thresholds) |
| --- | --- | --- | --- | --- |
| sim Misty beaten / deaths | 90.8 / 6.3 % | 92.5 / 4.7 % | 93.5 / 3.7 % | 94.2 / 3.0 % |
| sim Misty p50 | 30:42 | 30:57 | 31:07 | 31:23 |
| (b) wall s per Misty | 2 410 | 2 383 | 2 379 | **2 383** |
| (a) EHT at WR+20m | **192.2 h** (91) | 201.5 h (88) | 207.9 h (86) | 219.1 h (82) |
| played, beat Misty | 14 of 16 | | | **16 of 16** (`pbpot-p8-s81..96`) |
| played Misty battle end, median (min-max) | 28:37 (27:14-30:42) | | | 29:48 (28:54-31:30) |
| paired by seed (14) | | | | **+92 s median** (+63 mean); Brock end +22 s |
| gap to the WR at the Misty battle end | +36 s | | | +107 s |

Reading: **the Potions buy survival with time, and the two objectives disagree.** (b) gains 27-31 s per Misty (deaths
6.3 -> 3.0 %); (a), which pays steeply for every second at Misty through the post-Misty model, loses 5-14 % (its noise
is about 10 %, but the order is monotone in the time spent). Played, the cost is larger than simulated: Misty +22 s
(Potions at 60 %: 8 menus against 5-6), Route 3 +9, Mt. Moon +10, the forest ball +9, the mart +7. `play-verify` passes
on `pbpot-p8-s83` and `s91` (17 checkpoints each). Found on the way: with 0 Potions at Pewter, a top-up to 13 leaves
¥418 and the Magikarp is skipped again (4 of 16); `pewter_potions` 12 always leaves the ¥500.

## The Spearow hunt, Sammy, Route 3 in Torrent (phase 11, 2026-11-30, `p7-misty`)

**Where Main97 catches his Spearow** (`video-analysis/main97-spearow.md`, read frame by frame). Both the WR and
the LeafGreen stream run 18417 hunt Route 3's **middle** grass (x 33-47, y 11-16, Lass Robin (40, 11) on its top
row; `decompiled/data/maps/Route3/map.json`), entered from James's spot right after his fight: about 11 grass steps
to a Lv 6 Spearow (WR, video 1117, run 18:32), about 15 steps to a Mankey and 4 more to a Lv 6 Spearow (S18417, run
18:16). He is in Torrent at 13/40; Tackle once (the bar to about 45-50 %), then Poke Balls (1 and 2 thrown), no
Potion, 2 and 3 menus, 29 and 40 s of battle; no heal at the Route 4 Center after. Not the east patch beside the
Route 4 exit; and not the phase-7 "Route 3 hunt", which started at the Pewter mart and walked Route 3 first.

**The hunt is the encounter LCG plus the species roll.** The rate test draws from a private LCG seeded once at the
title exit (`decompiled/src/wild_encounter.c:302-307,661-671`, `include/random.h:20`): with seed 51591 the k-th test's
outcome is fixed, and the gates (`Random()`: the 5 % cooldown bypass, `:750-754`; the 60 % boundary gate,
`:348-353`) only decide which checks test. `frlg-human play-inspect` now prints the LCG index; read at the
checkpoints of 48 played attempts (calib v9):

| checkpoint | index (min-max) |
| --- | --- |
| forest-north = mt-moon-pc (Route 3's walk makes no test, 48 of 48) | 69-75 |
| mt-moon-1f, miguel, mega-kick (Mt. Moon under Repel: every check after the cooldown tests) | +65-73, +194-205, +9-14 (mega-kick 341-357) |

From index 71 the hits fall on tests 14, 19, 23, 44, 46, 48, 58 (first test after the hunt starts); from the Route 4
indices on tests 1-10, then every few. So a hunt's walking is nearly deterministic for its index and its encounter
count; the spread is the species (35 % Spearow, geometric). Check (`tools/hunt_lcg.py validate`): the model's checks
to the played encounter count, from the played index, put **46 of 47 Route 4 hunts** (p3-p6) and **11 of 11 Route 3
hunts** inside its 90 % band (the controller counts 2 checks fewer: grass on the walk there). Played encounters to
the Spearow: 3.6 mean over 47 Route 4 hunts (MLE rate 0.28; with the three uncapped grinds 0.33): the table's 35 %
and some bad luck (one hunt of 19).

**Simulator** (`simx::hunt_checks`, `run_hunts`): it walked a hunt one check at a time with a fresh cooldown each
check (a 1 %-a-check model, about 95 checks an encounter against 10 played). Now: the exact LCG from the setup seed,
the cooldown and buff carried across the hunt, the entry gate, the index set from the played list at forest-north and
advanced by the played Mt. Moon rolls (`StageCal::wild_idx`, `wild_rolls`), 0.30 s a check (`hunt_check_s`, least
squares over 47 played hunts: 0.304 s a check + 9.55 s a run battle). Route 3 and the Miguel-to-tutor walk had 5 and
10 random checks; no played attempt met a wild battle there, so 0 (calib v9). Hunts can follow a trainer
(`after: TRAINER_...`; the controller's `pbook::run_hunts` from `early::route3`). Simulated Route 4 hunt (Misty
beaters, n 10 000): mean 67 s, p50 60, p90 108; played (minus the 7 s walk there) mean about 76 (the played
encounter counts ran high).

**Route 3 hunt against Route 4** (rule: right after James, if HP >= 18 (`route3_hunt_min_hp`) and a ball; a Potion
before it at HP <= 6, in the catch at HP <= 10; the Route 4 hunt stays as the fallback, the reset after it):

| | Route 4 only (p6) | Route 3 after James |
| --- | --- | --- |
| walk to the grass | 7.1 s | 1.5 s |
| catch battle, played mean (median) | 39.8 (34.2) s, Lv 8-12 | 38.5 (34.4) s, Lv 6-8 |
| model: checks to the Spearow, index 71 / 349 | 34 | 44 (the first hit 12-14 tests in) |
| sim (b), seed 31, Potion HPs 6 / 10 tuned | 2 446 | 2 460 (no HP gate), **2 446** (gate 18) |
| sim Misty p50 | | -2 to -5 s |
| played, 11 paired resumes from `pewter-mart` (`pbhunt-a6` / `a7`) | | Mt. Moon Center +72 s mean (the hunt), Misty start -23 s mean (-28 median), one Misty death |

The Potions are the cost: after James the carry is at 43 % (in Torrent 23 % of the time) and the in-catch Potions
are missing at Misty (sim Misty win 96.8 -> 95.7 % without the gate). The 18-HP gate sends low carries to the Route 4
hunt after the Center. Throwing at full HP (`spearow_throw_below` 1.0) loses badly (2 465 -> 3 777: five balls at 34 %
run out); 0.7 ties 0.5.

**"No Spearow by step N: walk on and reset at the end of Route 4"**: the hunt is memoryless (each encounter 35 %, about
10 checks and 9.6 s apart), so the expected rest of a hunt is the same at any point, about 30 s, while a reset throws
away about 19 minutes. Simulated: a 20 s cap on Route 3 with no Route 4 hunt is 2 490 against 2 446-2 460. Not adopted;
the timer resets (`misty_reset_s`) cover the extreme tail.

**More Potions** (a probe, not a rule): topping the Pewter mart up to 12 instead of 10 gives 2 409-2 420 (-37 s per
Misty), but the played marts end with 8 money (Repels, Potions, Awakenings, Antidotes); it would cost Awakenings.
Open.

**Sammy (3.2 % deaths).** At Sammy the carry is Lv 6 in every attempt (224 exp; Bubble comes at Lv 7,
`decompiled/src/data/pokemon/level_up_learnsets.h:101-104`), so the "Bubble" rule fell back to Tackle. New rules: one
Tail Whip on the first turn while below Lv 7 (`sammy_tail_whips`), Tackle after it; a Potion at 30 % (own param), and
at 8 HP when poisoned (Poison Sting up to 4, crit 9, plus the tick max HP / 8, `battle_util.c:805-813`). Simulator
(n 10 000, seed 31): whip 1 2 460 -> 2 440, 2 whips 2 438-2 443; poisoned Potion 8 HP 2 440 (12 and 14 HP lose:
2 487-2 566, the Potions are missing at Liam and Brock); Potion at 40 % 2 432, 50 % 2 461; pre-heal 14 / 17 flat.
Sammy deaths 3.2 -> 1.5 % (whip, 30 %, poison 8) or 1.0 % (40 %); Liam / Brock deaths rise with the Potions spent
(sim: Liam 0.4 -> 0.5 %, Brock 1.2 -> 1.1 %). Played from `tutorial` with 40 % (`pbhunt-b7`, 11 seeds): two Brock deaths with no Potion
left, so the committed threshold is 30 % (sim 2 434 against 2 428). Played from power-on with 30 %: one Sammy death
(s81: 8/21 poisoned, Tackle, dead), one Brock death (s92), in 16.

**Route 3 in Torrent** (task: Colton, Greg and James in Torrent like Main97). Package: no forest-exit cure, a poison
walk to 5 HP and the Antidote before Liam, no pre-heals at Liam / Brock / Route 3, in-battle Potions at 20 / 15 / 10 %.
Simulator (seed 31): Misty p50 -23 s, but deaths 7.4 -> 28.8 % (Brock 14 %, Liam 3.6 %, Greg 4.1 %, Colton 2.2 %),
(b) 2 432 -> 2 841. Route 3 only (Brock potion 20 %, Route 3 heal 0, potion 15 %): 2 470. Played from `tutorial`
(`pbhunt-t7` against `pbhunt-b7`, same seeds): three Brock deaths in 11; where both lived, Colton to James -19 s
median, Misty end +6 s median. **Rejected**: our carry cannot take Brock at Torrent HP without Main97's Potions-free
luck; the Route 3 entries in Torrent cost more in deaths than the 10-20 s they save.

**Results** (simulator n 10 000, seed 21, calib v9, same binary for both; played from power-on, seeds 81-96):

| | p6-misty | **p7-misty** |
| --- | --- | --- |
| sim Misty beaten / deaths / resets | 89.0 / 8.2 / 2.9 % | 89.7 / 7.5 / 2.8 % |
| sim Sammy deaths | 3.2 % | 1.5 % |
| sim Misty p10 / p50 / p90 | 29:40 / 30:55 / 32:25 | 29:25 / 30:42 / 32:12 |
| (b) wall s per Misty beaten | 2 447 | **2 434** |
| (a) EHT at WR+20m | 184.0 h (89) | **173.4 h** (95; noise about 10 %) |
| played, beat Misty | 15 of 16 (`pbexp-p6-s81..90`, `pbexp-p6fix-s92`, `pbhunt-p6-s93..96`; s91 Sammy) | 14 of 16 (`pbhunt-p7-s81..96`; s81 Sammy, s92 Brock) |
| played Misty battle end, median (min-max) | 29:11 (27:04-32:19) | **28:37** (27:14-30:42) |
| paired by seed (13 seeds both beat Misty) | | **-43 s median** (-46 mean) at the Misty battle end; -10 s at Brock's end (the Tail Whip Sammy) |
| played Route 4 and Cerulean to Misty | 175 s (95-382) | 99 s (95-110): every attempt hunted on Route 3 |
| played to the Mt. Moon Center | 31 s | 99 s (70-134) |
| gap to the WR at the Misty battle end | +69 s (15 seeds; +44 on the 11 of phase 10) | **+36 s** |

The p6 medians here use 15 seeds; phase 10's +44 s used 11 (s93-96 were not played then). Gap table (p7, 14
attempts): New Game to the lab -6, lab +10, Route 1 -57, parcel and old man +27, to Sammy -92, Sammy +3, to Liam +3,
Liam and Brock +25, to the mart exit +6, Colton-Greg-James +41 (14 menus to 9), to the Mt. Moon Center +41 (the hunt),
Mt. Moon +2, fossil and tutor +4, Route 4 and Cerulean +1, Misty +7, total **+36 s**.

## Exp audit (phase 10, 2026-11-29, `p6-misty`)

**Formula** (`decompiled/src/battle_script_commands.c:3166`, `Cmd_getexp`): `expYield x level / 7` for the fainted
mon, x1.5 in a trainer battle (`:3233-3235`), split between the mons sent in; catching gives none (exp is paid on a
faint only). Squirtle is Medium Slow (`species_info.h`; Lv 7 236, 8 314, 10 560, 11 742, 12 973, 13 1261, 14 1612,
15 2035). Parties from `src/data/trainer_parties.h`, Route 1 levels from `src/data/wild_encounters.json`
(`sRoute1_LeafGreen`: Pidgey / Rattata Lv 2-5, Pidgey Lv 5 in the 1 % slot only).

| exp source | exp |
| --- | --- |
| lab rival (Bulbasaur 5) | 67 |
| Route 1 wild Pidgey / Rattata Lv 2 / 3 / 4 | 15-16 / 23-24 / 31-32 |
| Bug Catcher Rick (Weedle 6, Caterpie 6), optional | 133 |
| Sammy (Weedle 9) | 99 |
| Liam (Geodude 10, Sandshrew 11) | 402 |
| Brock (Geodude 12, Onix 14) | 544 |
| Colton (Caterpie 10, Weedle 10, Caterpie 10) | 335 |
| Greg (Weedle, Kakuna, Caterpie, Metapod 9) | 475 |
| James (Caterpie 11, Metapod 11) | 293 |
| Robby (Caterpie, Metapod, Caterpie 10) | 377 |
| Rocket Grunt (Rattata 13, Zubat 13) | 307 |
| Miguel (Grimer, Voltorb, Koffing 12) | 787 |

**Per fight, p5 played against Main97.** Our 12 played p5 attempts (`pbtor-p5-s81..92`) carry exactly the same exp
into every fight (no wild KO before Misty): the column is deterministic. Main97's levels are read off the videos
(`video-analysis/main97-torrent.md` for Liam on; the Route 1 fights below). X = wild exp he has that we do not; the
bounds come from his level at each fight.

| fight | our exp, Lv (p5) | WR Lv | S18417 Lv | WR: X | S18417: X |
| --- | --- | --- | --- | --- | --- |
| Sammy | 202, 6 | 7 | 6 | >= 34 | < 34 |
| Liam | 301, 7 | 8 | 8 | >= 13 | >= 13 |
| Brock | 703, 10 | 11 | 10 | >= 39 | < 39 |
| Colton (Brock's exp in) | 1247, 12 (Bubble) | 13 (Water Gun) | 13 (Water Gun) | >= 14 | >= 14 |
| Greg | 1582, 13 | 14 | 13 | >= 30 | < 30 |
| James | 2057, 15 | 15 | 15 | | |
| Robby | 2350, 15 | 15 | 15 | | |
| Rocket Grunt | 2727, 16 | 16 | 16 | | |
| Miguel | 3034, 16 | 16 | 16 | | |
| Misty (two Rare Candies) | 5460, 20 | 20 | 20 | | |

**Where the gap comes from: one Route 1 fight.** Read off the videos (`frame-sheet.sh`, 1-4 s cells):
- WR: two Route 1 wild battles on the first crossing, video 220-246 (Rattata Lv 2, 16 exp) and 257-284 (Rattata
  Lv 3, 24 exp), 3 Tackle menus each, 26-27 s each; Lv 7 (18/24) after the second. X = 40: Lv 11 at Brock by one exp
  point (743 against 742). No wild KO in the forest (two catches, one run).
- S18417 (LeafGreen, the current route): the first crossing has no battle; on the third crossing (back north with the
  Pokedex, video 8780-8800) one wild Pidgey Lv 3, Tackle, "gained 23 EXP. Points!", 22/22 -> 16/22, then straight to
  the old man. X = 23, inside the [14, 30) the levels allow. **This is our seed's one encounter**: seed 51591 puts
  it on the third Route 1 crossing; we run from it, he fights it.

So the level gap is exactly the 14-40 exp of the Route 1 fights. Our p5 carry ends Brock at 1247 exp, 14 short of
Lv 13 (1261): Water Gun comes inside Colton's fight instead of at Brock's end. Any Route 1 KO (15-39 exp) closes it.
The gap is also shorter than phase 9 said: it runs from Liam to Greg only. From James on our levels equal his
(Greg's 475 exp catch up), so Mt. Moon is fought at his levels; the phase-9 Center-skip verdict was about HP and
Potions, not levels.

**Simulator fixes found on the way** (both change every number, so p5 is re-scored below on the same binary):
1. **Wild levels** were drawn from `min..=max+1` (`Rng::range` is inclusive and was called with `max + 1`): half the
   wild mons one level too high, a Lv 5 Rattata on Route 1. The game draws `lo + Random() % (hi - lo + 1)`
   (`decompiled/src/wild_encounter.c:155-174`, `ChooseWildMonLevel`). Fixed in `simx::wild_battle`. `pbfid --wild`
   replays played levels, so the fidelity check could not see it.
2. **Wild menus cost 10.46 s** (the trainer fights' `turn_s`): +40 s for the Route 1 fight against +19 s played.
   calib v8 `wild_turn_s` 5.2 s, fitted on 12 paired played resumes (below). The Route 4 Spearow hunt drops from
   79 to 74 s in the simulator (62 s played in p3), the same direction.
3. `pbsim --fights`: per trainer, the carry's level distribution, exp, HP, Torrent share, Potions, Water Gun and
   win rate at the start (the table above is that output's played counterpart).

**Pricing the sources** (played resumes of `pbtor-p5-s81..92` from `deliver` to `mt-moon-pc`, same seeds, tags
`pbexp-c0` run / `pbexp-r1` fight / `pbexp-r1c` fight + Viridian Center; medians of the paired differences):

| | Route 1 stage | Pewter (Liam, Brock) | Route 3 (Colton, Greg, James) | at the Mt. Moon Center | Colton turns |
| --- | --- | --- | --- | --- | --- |
| fight the Route 1 encounter (11 of 12; s84 died to Sammy) | +18.6 s (3-7 Tackle menus, 3-14 HP lost) | +7.9 s | -37.7 s (mean -24) | **-21.9 s** | 7.3 -> 5.2 |
| ... and heal at the Viridian Center (12 of 12) | +38.6 s (the Center +19.9 s) | +14.1 s | -9.0 s (mean +1.4) | +39.1 s | 7.3 -> 5.8 |

The Center loses because a full carry reaches Colton, Greg and James out of Torrent (in Torrent at Greg 8 of 11
without it, 5 of 12 with it): Main97's HP economy, measured. In the simulator:

| n 10 000, seed 21, calib v8 | (b) s per Misty | deaths | Misty p50 |
| --- | --- | --- | --- |
| p5 | 2 480 | 8.4 % | 31:08.6 |
| p5 + the Route 1 fight | 2 518 | 11.6 % | 31:04.5 |
| + cure Sammy's poison at the forest exit | 2 480 | 9.1 % | 31:06.5 |
| + 2 free Potions (a probe, not a rule) | 2 456 | 7.3 % | 31:08.7 |
| + the optimiser's early heals (`p6-misty`) | **2 470** | 8.2 % | 31:09.2 |
| `p6` + Viridian Center | 2 459 | 6.3 % | 31:20.9 |
| `p6` + Rick at Lv 6 (133 exp) | 2 544 | 10.1 % | 31:46.0 |
| p5 + the forest cure and Brock Potion at 40 % (no fight) | 2 461 | 7.3 % | 31:10.2 |

The fight's cost is Potions, not time: its damage reaches Sammy, his poison is walked down to 3 HP on the way to
Liam (the sim and the controller cure at 3 HP), and Liam and Brock run out of Potions (Brock win 98.5 -> 94.6 %).
The new forest rule (`forest_cure_hp`, an Antidote at the forest exit when poisoned) and the optimiser's heals
(`pbsim --opt` n 4000 seed 31, two passes: `sammy_heal_hp` 10, `liam_heal_hp` 14, `brock_potion_below` 0.4) buy it
back. Rick and the Viridian Center lose or tie; more Route 1 or forest fights are not needed (one KO is enough) and
cost grass steps. In the simulator the whole package is a tie with p5 tuned the same way (2 470 against 2 461,
inside the noise); played, it is ahead (below).

**Main97's Torrent levers with the stronger carry** (`pbsim --opt` n 4000 seed 31, two passes from `p6`):

| lever | result | kept |
| --- | --- | --- |
| skip the Mt. Moon Center (`center_below` 0) | 2 628-2 652 against 2 463-2 465; n 10 000: Misty beaten 83.0 against 88.7 %, Miguel deaths 3.4 %, Misty 5.3 % | no |
| stall into Torrent on a Caterpie (`stall_below` 0.4 / 0.5) | 2 463-2 480 against 2 465 (noise) | off |
| Route 3 heals (`route3_end_heal_below`, `route3_heal_below`), Rocket / Miguel pre-heals | flat (+-2 s) | unchanged |
| Route 3 in-battle Potion at 10 % / 30 % | 2 604-2 683 / 2 491 | 20 % kept |
| Brock in Torrent (`brock_heal_hp` 0 / 5, `brock_steer_hp` 8) | flat | unchanged |

So the level was not what kept the Center: at Mt. Moon our carry was already at his level. Miguel from 20-30 % HP
without the heal still kills (Grimer survives Torrent Water Gun; Poison Gas, Disable).

**Results** (`p6-misty`; simulator n 10 000 seed 21 on the same binary and calib v8 for both):

| | p5-misty | **p6-misty** |
| --- | --- | --- |
| sim Misty beaten / deaths / resets | 88.6 / 8.4 / 3.0 % | 88.7 / 8.2 / 3.1 % |
| sim section end p10 / p50 / p90 | 29:38 / 31:09 / 33:03 | 29:41 / 31:09 / 33:02 |
| (b) wall s per Misty beaten | 2 480 | **2 470** |
| (a) EHT at WR+20m | 198.4 h (82 successes) | **199.0 h** (82) |
| played from power-on, seeds 81-92 | 12 of 12 (`pbtor-p5-s81..92`) | 11 of 12 (`pbexp-p6-s81..92`; s91 died to Sammy; s92 see below) |
| played Misty battle end, median (min-max) | 29:24 (27:48-30:26) | **28:45** (27:04-32:19) |
| played to the Brock battle end, median | 13:01 | 13:33 |
| played Brock end to the Misty battle end, median | 972 s | **945 s** |
| played Colton-Greg-James, median (menus) | 200 s (15) | 183 s (15) |
| gap to the WR at the Misty battle end | +82 s | **+44 s** |

s92 beat Mt. Moon and stopped in Cerulean on a controller bug (the second Rare Candy eaten by the first use's
settle, then "not in the bag"); fixed (`early2::eat_candies` stops on an empty bag), and its replay from the
`mega-kick` checkpoint (`pbexp-p6fix-s92`) beat Misty at 27:18 (its split). The table counts that replay. The
simulator calls p6 and p5 a tie; the played medians move 39 s, of which the Route 4 hunt (95-382 s) carries a
large share: 11-12 attempts a side do not separate a 10 s effect from the hunt's spread.

**Gap table** (`tools/gap.py`, the 11 played p6 attempts that beat Misty):

| section | WR | played median (min-max) | gap | menus WR / played |
| --- | --- | --- | --- | --- |
| New Game to the lab battle | 133 | 124 (116-163) | -9 | |
| lab rival and out of the lab | 62 | 72 (71-83) | +10 | 7 / 5 |
| Route 1 to Viridian | 89 | 32 (32-33) | -57 | |
| parcel, Pokedex trip, old man (our Route 1 fight) | 189 | 215 (210-232) | +26 | |
| Route 2 and the forest to Sammy | 160 | 68 (68-79) | -92 | |
| Sammy and out of the forest | 81 | 96 (73-114) | +15 | 6 / 7 |
| to the gym, Liam | 35 | 38 (32-39) | +3 | |
| Liam and Brock | 132 | 153 (142-169) | +21 | 5 / 9 |
| Brock end to the Pewter mart exit | 59 | 65 (64-65) | +6 | |
| to Colton | 29 | 28 (28-28) | -1 | |
| Colton, Greg, James | 140 | 183 (165-197) | +43 | 9 / 15 |
| to the Mt. Moon Center | 58 | 31 (29-48) | -26 | |
| Mt. Moon (Robby, Rocket, Miguel) | 317 | 313 (295-357) | -4 | 10 / 16 |
| fossil and the Mega Kick tutor | 42 | 46 (46-53) | +5 | |
| Route 4 and Cerulean to Misty | 98 | 175 (95-382) | +78 | |
| Misty | 59 | 70 (52-206) | +11 | 5 / 6 |
| Misty end to Water Pulse taught | 31 | 37 (36-40) | +6 | |
| **New Game to the Misty battle end** | **1682** | **1725** (1624-1939) | **+44** | 42 / 58 |
| to the Brock battle end | 881 | 813 (774-833) | -68 | 18 / 21 |
| Brock end to the Misty battle end | 801 | 945 (830-1116) | +144 | 24 / 37 |

What is left after Brock: Route 3 is still 6 menus over his 9 (Water Gun now from Colton's first mon, but out of
Torrent more often: he enters all three in Torrent), Mt. Moon 6 over (the Center heal puts us out of Torrent), and
Route 4 + Cerulean +78 s (the Spearow hunt he does not need: he meets one on Route 3).

## Torrent (phase 9, 2026-11-29, `p5-misty`)

**What Main97 does** (`video-analysis/main97-torrent.md`, external evidence: the WR and the 2026-11-12 stream's
run 18417, every fight from Liam to Misty read off the video). From Sammy's poison (walked down to 4-6 HP, Antidote
before Liam) to the Cerulean Center he uses **no Potion and no Center heal**: the Route 4 Center is entered for the
PC or the Magikarp only. Every trainer fight from Liam to Miguel starts in Torrent (19 of 19 over both runs), at
4-13 HP; Water Gun (x1.5 at HP <= max / 3, `decompiled/src/pokemon.c:2500-2501`) one-shots every Route 3 and Mt. Moon
mon but Grimer and Voltorb, so Route 3 + Mt. Moon take 19-20 menus. The HP stays in the window by itself: the foe
rarely acts, the hits he does take are 2-5 HP, and a level-up raises HP and the threshold together. Once in S18417 he
stalls a turn with Tackle to take a Caterpie's hit before a level-up would push him out.

**Rules tried** (`playbook.json`, each a parameter so `pbsim --opt` can turn it off):

| rule | parameter(s) | optimiser (n 5000, seed 31, (b) s per Misty) | kept |
| --- | --- | --- | --- |
| skip the Route 4 Center heal (Magikarp only) | `center_below` 0 | 2 771-2 781 against 2 481-2 524 with the heal (best Torrent-tuned settings: 2 599 against 2 524; Misty beaten 83.2 against 86.2 %, p50 12 s faster) | no |
| stall into Torrent on a Caterpie (Tackle while out of Torrent, at most `stall_below` of max HP, at least `stall_floor_hp`) | `stall_below` 0 / 0.4 / 0.5 / 0.6 | helps only without the Center heal (2 599 against 2 690 at 0); with the heal 2 505 at 0 against 2 512-2 524 | off (0) |
| no heal between Route 3 and Mt. Moon | `route3_end_heal_below` | 0.15 (was the shared 0.3) | 0.15 |
| Mt. Moon pre-heals / in-battle Potion | `mtmoon_heal_below`, `rocket_heal_below`, `miguel_heal_below`, `mtmoon_potion_below` | Robby 0, Rocket 0.6, Miguel 0.9, Potion 0.3 | yes |
| a Potion on poison at Miguel | `miguel_poison_hp` | no gain (0, 12, 20 equal) | off |
| Torrent entry before Liam (poison walk, Antidote) | `liam_steer_hp` | no change (the simulator's carries rarely reach Liam poisoned) | off (99) |
| lower Liam / Brock heals (Brock in Torrent) | `liam_heal_hp`, `liam_potion_below`, `brock_heal_hp`, `brock_potion_below`, `brock_steer_hp`, `sammy_heal_hp` | flat or worse (2 481-2 515) | unchanged |
| the Cerulean mart's Awakenings and Antidotes at the Pewter mart, no Cerulean mart | `cerulean_mart` 0 (controller `early::pewter_mart`, `early2::cerulean`; calib v6) | -22 s at Cerulean, +5 s at Pewter; Main97 skips that mart too | yes |

**Why the simulator says no to Main97's Mt. Moon** (the decision the gap table pointed at). Our carry is a level
behind his from Liam on (Lv 7 at Liam against his 8: he fights the Route 1 encounters, which the simulator rejects
because they cost Potions with Tackle only, phase 7), so it reaches Colton at Lv 12 without Water Gun and Mt. Moon a
level lower. Without the heal it enters the Rocket and Miguel at 20-30 % HP: Rattata's Quick Attack moves first and
Hyper Fang hits up to 13 (crit 27), Grimer survives Torrent Water Gun and can Poison Gas (max HP / 8 a turn,
`decompiled/src/battle_util.c:805-813`) or Disable it. In the old engine's single-fight check (`frlg-human battle
TRAINER_SUPER_NERD_MIGUEL 16`, no Potions) a Lv 16 Wartortle beats Miguel 71 % of the time from 21 % HP and 99 %
from full. Main97 survived it 2 of 2 at 10 and 12 HP. The time the Torrent Mt. Moon saves (about 12 s at the p50
here, fewer than his because fewer of our fights start in Torrent) is less than 3 points of deaths at 23 minutes
cost. That is a statement about our carry and our objective, not a claim that Main97 is wrong.

**Rendered** (`playbook.md`): every Water move fact now says what Torrent changes ("Water Gun (2 hits; OHKO in
Torrent)", `facts::ko_fact_both`), every foe mon carries its worst hit on the weakest accepted starter ("Tackle hits
up to 4, crit 8", `facts::worst_hit`, `battle::damage_max`): the floor of the HP window. Route 3's notes give the
window (in Torrent, above the foe's worst hit) and its target HP at the end (>= 15 %).

**Results** (simulator n 10 000 seed 21, both playbooks under calib v7 and the same binary; played from power-on):

| | p4-misty | **p5-misty** |
| --- | --- | --- |
| simulator Misty beaten / deaths / resets | 87.5 / 9.3 / 3.2 % | 88.5 / 8.4 / 3.1 % |
| simulator section end p10 / p50 / p90 | 30:01 / 31:33 / 33:28 | 29:46 / 31:16 / 33:11 |
| (b) wall s per Misty beaten | 2 535 | **2 491** |
| (a) EHT at WR+20m | 224.4 h (72 successes) | **205.4 h** (79) |
| played | 11 of 12 beat Misty (`pbgap-p4-s61..72`) | **12 of 12** (`pbtor-p5-s81..92`) |
| played Misty battle end, median (min-max) | 30:02 (28:16-32:34) | **29:24** (27:48-30:26) |
| played section end (Water Pulse taught), median | 30:39 | **30:01** |
| played Colton-Greg-James, median | 216 s (16 menus) | 200 s (15) |
| played Route 4 and Cerulean to Misty, median | 235 s | 173 s (no mart; the hunt varies) |
| gap to the WR at the Misty battle end | +120 s | **+82 s** |

The (a) and (b) differences are within the simulator's noise for (a) (about 10 %); (b) is paired (same seeds). The
played medians move more than the simulator's p50 (-38 s against -16 s): 12 attempts a side, the Spearow hunt
dominates the spread.

## Gap to Main97, power-on to Misty (2026-11-29)

Reproduce: `python3 human-run/playbook/tools/gap.py <run dirs>` (stdlib). WR landmarks:
`video-analysis/data/wr-landmarks-misty.json`, read off the WR VOD with the METHOD.md pipeline
(`wr-3.25.25-main97.md`, "Landmarks to Misty"). The WR is the only full video of a run to Misty; it is the
FireRed-era route, and the LeafGreen PB (27:43) has only its splits, which are the WR's to within 18 s at Brock and
Misty (STRATEGY.md 3.1: 14:23 / 27:43 against 14:40 / 28:01), so the WR stands in for both.

**Measuring point.** Main97's splits are pressed at the battle-end fade: "Misty 28:01" is the Misty battle's end.
Our "time at Misty" (31:05, the `cerulean` section end) is later: after the badge text and the TM03 (Water Pulse)
teach. Main97 teaches Water Pulse right after the gym too (28:32.7). Like for like, the p3 gap was **+144 s at the
Misty battle end** (30:26 against 28:01; +163 s against the LG PB's 27:43) and +152 s at Water Pulse taught, not
the 202 s the two headline numbers suggest. The run timer is video - 4.8 s, not - 35 s (both start at New Game).

**Table** (p3-misty as played, `pbsp-p3-s41..50`, medians of 10; seconds; "menus" are trainer-battle action
menus; our battle end is the "battle over" event, before the closing text, so 3-5 s a fight sit in our field
column that the WR has in its battle column). Attribution: a playbook choice is what is done (fights, turns at
10.5 s each, `calib.turn_s`; catches, hunts, heals, pickups, purchases), the controller is how fast the same thing
is done (walking, text, menus).

| section | WR | played | gap | WR trainer / other / field | played trainer / other / field | menus WR / played | playbook | controller (and accounting) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| New Game to the lab battle (bedroom, starter, Oak) | 133 | 131 (116-158) | -2 | 0 / 0 / 133 | 0 / 0 / 131 | | (the ball wait, 12 s median) | about even |
| lab rival and out of the lab | 62 | 65 | +3 | 55 / 0 / 7 | 49 / 0 / 16 | 7 / (mashed) | | +3 |
| Route 1 to Viridian | 89 | 32 | -57 | 0 / 54 / 36 | 0 / 0 / 32 | | -54: seed 51591 has no battle here; the WR fights two wild mons | -3 |
| parcel, Pokedex trip, old man | 189 | 196 | +7 | 0 / 37 / 152 | 0 / 38 / 158 | | | +7 (walking and text) |
| Route 2 and the forest to Sammy | 160 | 68 | -92 | 0 / 79 / 81 | 0 / 0 / 68 | | -79: the WR catches Weedle and Caterpie here; we defer the bugs past Misty (the grass-avoiding walk meets none) | -13 |
| Sammy and out of the forest | 81 | 92 (77-121) | +11 | 61 / 8 / 12 | 72 / 0 / 21 | 6 / 7 | +16: one more menu (Lv 6, Tackle only), the Antidote (0.8) and a Potion (0.6) | -5 |
| to the gym, Liam | 35 | 32 | -3 | | 0 / 0 / 32 | | | -3 |
| Liam and Brock | 132 | 145 (129-155) | +14 | 121 / 0 / 11 | 129 / 0 / 17 | 5 / 10 | +52: Bubble out of Torrent, 2 hits a mon (the WR enters Brock in Torrent: 1 menu a mon), Potion 0.6 | -38 (our fights' fixed text is shorter, plus the accounting) |
| Brock end to the Pewter mart exit | 59 | 59 | 0 | | 0 / 0 / 59 | | | 0 |
| to Colton | 29 | 28 | -1 | | | | | -1 |
| **Colton, Greg, James** | 140 | **243** (215-294) | **+103** | 128 / 0 / 12 | 219 / 0 / 24 | 9 / 19 | **+105**: Tackle at Colton (Water Gun comes at Lv 13 inside the fight), Water Gun in 2 hits out of Torrent (the WR one-shots in Torrent), 1.9 Potion menus | -2 |
| to the Mt. Moon Center | 58 | 43 | -14 | 0 / 27 / 30 | 0 / 0 / 43 | | -27: the WR catches its Spearow here (Route 3 east, 1119) | +13 (the Center heal, the Magikarp buy, Robin's wait) |
| Mt. Moon (Robby, Rocket, Miguel) | 317 | 309 (304-386) | -8 | 133 / 84 / 100 | 165 / 0 / 144 | 10 / 17 | +74 (7 more menus: Water Gun 2 hits, out of Torrent), +16 (4 Repels), -84 (the WR's Zubat and Paras catches and the evolution scene) | -14 |
| fossil and the Mega Kick tutor | 42 | 46 | +4 | | 0 / 0 / 46 | | | +4 |
| **Route 4 and Cerulean to Misty** | 98 | **187** (169-253) | **+89** | 0 / 0 / 98 | 0 / 47 / 138 | | **+70** Spearow hunt (62 s median + 8 s of walk; required, the WR met its Spearow on Route 3), **+28** hidden Rare Candy, **+15** the second candy, **+26** the Cerulean mart, -15 the WR's PC deposit | about -35 (our Route 4 and Cerulean walk is shorter than the WR's) |
| Misty | 59 | 82 (47-209) | +23 | 59 / 0 / 0 | 82 / 0 / 0 | 5 / 7 | +21: 2.5 Potion menus | +2 |
| Misty end to Water Pulse taught | 31 | 37 | +6 | | | | | +6 |
| **New Game to the Misty battle end** | **1682** (28:01.5) | **1826** (30:26) | **+144** | 557 / 289 / 836 | 729 / 85 / 968 | 42 / 60 | | |
| to the Brock battle end | 881 | 758 | -123 | | | 18 / 16 | -133 (catches deferred, no Route 1 battles), +68 (Sammy, Brock menus) | about -58 (most of it battle-end accounting) |
| Brock end to the Misty battle end | 801 | 1057 | +256 | | | 24 / 44 | about +290 | about -35 |

Reading:
- **The controller is not where the time goes.** Walking, text and menus for the same actions are within a few
  seconds of Main97's in every section (the largest, +13 s to the Mt. Moon Center, holds a heal and the Magikarp
  buy). Per action menu the controller is as fast as he is (Sammy 10.3 s against 10.1 s). Two controller bugs did
  cost time and are fixed (below): the field-poison whiteout on Route 3 (+16 s per attempt on average, 12.5 % of
  walks) and the mashed lab battle (no Tail Whip possible).
- **The gap is the playbook's, and after Brock it is fights.** 20 more action menus than the WR from Brock to Misty
  (44 against 24): Route 3 +10, Mt. Moon +7, Misty +2. Main97 fights Route 3 and Mt. Moon in Torrent and one-shots
  (STRATEGY.md 4: "Torrent for Route 3 through level 17"); we heal out of Torrent and need two Water Guns a mon.
  The second item is Route 4 and Cerulean: the required Spearow hunt (70 s; the WR met one on Route 3), the second
  Rare Candy (hidden, 43 s with eating it) and the Cerulean mart (26 s).
- **Before Brock we are 123 s ahead**, because the WR catches Weedle, Caterpie and fights two Route 1 battles
  (133 s), which our route defers past Misty (and the old model after Misty has to pay for them).

### Fixes (phase 8)

1. **The "Robin detour" was a field-poison whiteout** (controller). Replaying the 120 Route 3 resumes
   (`pbsp-p3-s41..50` x seeds 2000-2011 from `pewter-mart`) reproduced 15 detours; `FRLG_WALK_DEBUG=2` showed the
   player in `PalletTown_PlayersHouse_1F` right after the Robin wait: the carry left James poisoned at 13/40 HP, the
   walker checked the field guard once per plan, and the 77-tile plan to the Route 4 Center walked it to 0
   (`DoPoisonFieldEffect`, `decompiled/src/field_poison.c:93-118`, 1 HP every 4 steps). With one mon, a field faint
   whites out to the last heal spot, the player's house; the walker then walked back (603 tiles, the Route 2 and
   forest wild mons). Fix: the guard is checked before every step (`walk::follow`), and under the playbook a field
   faint is a death (`early::field_guard_due`). Re-run of the same 120: 0 whiteouts, 0 deaths, the stage mean
   327.7 -> 311.7 s (median 304 both), base sd 36.4 -> 5.3 s; the base (124.1 s with the Center heal) matches the
   simulator's 109.4 + 13.4, so the simulator needed no change: it never had the bug. Robin's wait itself (1-6 s)
   is inside the measured base.
2. **The lab battle is playbook-driven** (controller). The Oak tutorial controller has its own static
   `HandleInputChooseAction` (`decompiled/src/battle_controller_oak_old_man.c:184`, set at `:1799-1810` for
   `BATTLE_TYPE_FIRST_BATTLE`) and wraps the move menu in `OakOldManHandleInputChooseMove` (`:338-343`). The symbol
   table kept only the first of four same-named statics, so the action menu was never recognised and the mash
   picked Tackle. `SymbolTable::all` lists every address of a name; the battle driver accepts Oak's action handler
   (the one between `SetControllerToOakOrOldMan` and `OakOldManHandleInputChooseMove`) and move wrapper. Played: the
   rival battle now logs its menus and plays the rules (4 of 4 resumes whipped on turn 1).
3. **Tail Whip in the lab** (playbook, new `Cond::FoeTurnLt`, param `lab_tail_whips`): the optimiser picks 2
   (simulator n 20 000, seed 31: lab losses 7.3 / 5.0 / 2.5 % for 0 / 1 / 2 whips; 3 is worse). Each whip costs a
   menu, but a lost rival resets the attempt (assumption 7), so the losses dominate.
4. **Route 3 Potion thresholds** (playbook, `route3_potion_below` 0.3 -> 0.2 in battle, `route3_heal_below` 0.3
   -> 0.15 before a fight): more Water Guns in Torrent, fewer Potion menus. `pbsim --opt` n 10 000 seed 31, two
   passes: 2599 -> 2527 s per Misty (lab and Route 3 together). Colton deaths rise 0.1 -> 0.7 % in the simulator;
   0.1 in battle loses (2659 s).

### Results (phase 8)

| | p3-misty (before) | p4-misty (after) |
| --- | --- | --- |
| simulator, n 10 000 seed 21: Misty beaten / deaths / resets | 83.2 / 9.5 / 7.4 % | 87.5 / 9.3 / 3.2 % |
| simulator: section end p10 / p50 / p90 | 30:23 / 31:49 / 33:41 | 30:00 / 31:31 / 33:27 |
| (b) wall s per Misty beaten | 2 607 | **2 534** |
| (a) EHT at WR+20m | 248.7 h (62 successes) | **222.5 h** (73) |
| played from power-on | 10 of 10 beat Misty (`pbsp-p3-s41..50`) | 11 of 12 (`pbgap-p4-s61..72`; s61 died to Misty) |
| played section end (Water Pulse taught) min / median / max | 28:48 / 31:05 / 32:10 | 28:53 / **30:39** / 33:13 |
| played Misty battle end, median | 30:26 | **30:02** |
| played Colton-Greg-James, median (menus) | 243 s (19) | 216 s (16) |
| played Route 4 and Cerulean to Misty, median | 187 s | 235 s (Spearow hunts: 72 s of battles against 47; 12 hunts is a small sample) |
| gap to the WR at the Misty battle end | +144 s | +120 s |

The 12 played attempts after: section ends 28:53, 29:18, 29:33, 29:43, 30:29, 30:39, 30:45, 30:54, 30:57,
32:44, 33:13, and one Misty death. Same simulator binary for both columns ((a) differences under about 10 % are
noise).

## Results (2026-11-28, `p3-misty`: Spearow required, lab loss, Liam)

Reproduce: `frlg-human pbsim --n 10000 --seed 21 --rung WR+20m` (committed playbook and calib v5); the
same-simulator column is `p2-misty` (`git show 9410d340:human-run/playbook/playbook.json`) under the same
binary and calib.

| | p2-misty as committed (calib v3) | p2-misty, same sim (calib v5) | **p3-misty (calib v5)** | played p3-misty (`pbsp-p3-s41..50`) |
| --- | --- | --- | --- | --- |
| Spearow owned at Misty | 22.8 % | 21.5 % | **100 %** (6 of 10 000 reset at Route 4's end without one) | 10 of 10 |
| Spearow hunt time (Misty beaters) | | | 79.7 s mean | 62 s mean (43-117 s), plus 8 s of detour |
| lab rival lost | 7.0 % (all went on, none beat Misty) | 7.0 % | 7.0 %, reset at once | 0 of 10 |
| P(death before Misty) | 17.4 % | 17.2 % | **9.5 %** | 0 of 10 |
| of which Liam | 7.6 % | | **0.6 %** | 0 |
| resets | 0 | 0 | 7.4 % (lab 7.0, Misty too slow 0.4) | 0 |
| Misty beaten | 82.6 % | 82.8 % | **83.2 %** | 10 of 10 |
| time at Misty p10 / p50 / p90 | 29:30 / 30:43 / 32:04 | 29:13 / 30:26 / 31:50 | **30:23 / 31:49 / 33:41** | 28:48 / 31:05 / 32:10 (min / median / max) |
| (b) wall s per Misty beaten | 2 585 | 2 561 | **2 607** | |
| (a) EHT at WR+20m | 176.6 h (88 successes) | 165.2 h (94) | **248.7 h** (62) | |

Reading:
- **Spearow**: a hard rule now, and observable: catch the first one met on Route 3 or 4 (Tackle while the bar
  is above 50 %, then up to five Poké Balls, a Potion at 25 % HP), else hunt the Route 4 grass after the Mega
  Kick tutor (a Potion first at 30 % HP; up to 600 s), else reset at the end of Route 4. Spearow's catch rate is
  255 (`decompiled/src/data/pokemon/species_info.h:618-627`), so `Cmd_handleballthrow`
  (`decompiled/src/battle_script_commands.c:9549-9556`: odds = 255 x (3 max - 2 hp) / (3 max)) gives a Poké
  Ball 34 % at full HP, 79 % at half and a sure catch from 30 % (`sim::catch_prob`). Weakening to half is the
  cheap rule: throw_below 0.3 risks the KO and 1.0 runs out of balls (Misty beaten -9 and -11 points in the
  optimiser). Route 3 hunts lose: the controller walks most of Route 3 first (about 120 s of detour, calib v4)
  and two of four played Route 3 hunts died to field poison afterwards. Cost against p2 under the same
  simulator: +83 s at the Misty p50, (b) +1.8 %.
- **(a) rises** from 165 to 249 h because the composed post-Misty model rewards the Misty time steeply (every
  minute at Misty moves the WR+20m finish rate), and because p2's (a) never paid for the Spearow: the old model
  after Misty assumed one would be caught later at no cost. The two numbers are not like for like.
- **Liam**: about 670 of the 758 simulated Liam deaths were attempts that had lost the lab rival (no rival
  exp: Lv 6 without Bubble at Sammy and Liam; 0 of 696 lab losers beat Misty). The reset on a lost rival is
  the main fix (Liam deaths 7.6 % -> 0.9 %); the Liam in-battle Potion threshold 30 -> 45 % takes them to
  0.6 %. Probed and rejected by the optimiser: the Route 1 fight (Misty beaten 83 -> 78 %: Brock deaths 1.7 ->
  5.3 % and 0.8 % die on Route 1 itself; not understood, open), Rick (79.8 %), forest fights (no change: the
  walk meets almost nothing there), Liam's pre-fight heal at 14 or 18 HP (no gain).
- **Lab loss**: going on after a loss never reached Misty in 696 simulated losses, so the rule resets
  (`lab_loss_reset_s` 0; 99 999, i.e. go on, scored 2 795 against 2 741 s per Misty). A Tail Whip opener lowers
  the loss rate from 7.2 to 5.1 % in the simulator (2 719 against 2 731 s, inside the noise); the controller
  mashes the lab battle through the Oak tutorial controller, so it is not adopted (open).
- Reset thresholds on (a): `misty_reset_s` 2100 gave 281 h against 288 h at 2200 (n 10 000, seed 21, 53-62
  successes: inside the noise), 2300-99 999 gave 288 h; `brock_reset_s` does not bind. Kept at 2200.
- Simulator against played: the Misty median is 31:49 simulated, 31:05 played (10 runs); the hunt is 80 s
  simulated against 62 s played (7 of 13 played hunts met a Spearow first, against 35 % expected).
- Optimiser: `pbsim --opt` n 4000 seed 31, two passes over lab_loss_reset_s, the Spearow knobs, the Route 1 and
  forest fights, the Liam Potion and heal, Rick. Kept: Liam Potion 45 %, 5 balls per Spearow, hunt heal 30 %,
  in-catch Potion 25 %, lab reset.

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

0000000. New in phase 13 (2026-12-02):
   - Done: p9 (between p7 and p8 on every row), the threshold optimiser on both objectives, the exchange rate.
   - The decision is one number: the seconds at Misty a point of pre-Misty death is worth. (b) says 26, (a) at WR+20m
     says 0.6-1.4 (its slope rests on ~100 old trajectories and doubles between seeds 21 and 41), the candidates trade at
     12-13. The human picks the objective; then p7 (a) or p8 (b) is the playbook, and p9 is the hedge.
   - (a) is the wrong instrument for Potion questions while its post-Misty part is the old full-knowledge model: it
     treats every Misty beater as ~1 % of a success, so its own optimum runs to 14.5 % deaths. A post-Misty playbook
     (or more old trajectories, `--old-n`, for a steadier slope) would make it trustworthy.
   - Cheaper survival, not more Potions: the p7/p9 played deaths (s81 Sammy, s92 Brock) are before the mart, where
     p8's Sammy 40 % / Brock 50 % and the forest ball saved them. A p9 with only Sammy 0.4 (sim deaths 5.4 -> 4.8 %,
     Misty p50 +2 s at seed 31) is the cheapest point on the line and is not played yet.
000000. New in phase 12 (2026-12-01):
   - Done: Sammy / Liam / Brock fidelity at scale (four battle-engine fixes, all three fights inside now), the Potion
     budget priced, field-rule fall-through, `p8-misty` played (16 of 16, +92 s paired).
   - The objectives disagree on Potions: (b) says buy them (-27 s per Misty), (a) and the played clock say the time
     costs more. Next candidate to play: TM39 + `pewter_potions` 12 (always leaves the Magikarp money) with p7's
     thresholds (Sammy 0.3, Brock 0.4, Misty 0.5): sim (b) about 2 380-2 390, (a) about 200 h; or revert to p7 if (a) is
     the decision objective. The thresholds at 60 % for Misty cost 22 s played.
   - The Route 1 fight ends 1.0 HP lower in the emulator (40 played, SE 0.57; 3.9 against 3.6 turns): check the wild
     mon's nature (the simulator uses neutral) and our Tackle rolls.
   - The (a) composition charges our Misty time against the old full-knowledge post-Misty model; the Awakenings and
     the Magikarp are bought before Misty for that model's needs, which this objective cannot see.
00000. New in phase 11 (2026-11-30):
   - Done: where Main97 catches his Spearow (`video-analysis/main97-spearow.md`), the hunt's LCG model (checked on 58
     played hunts), the Route 3 hunt (a tie in the simulator; kept with the 18-HP gate), Sammy rules, Route 3 in Torrent
     (rejected), 16 played seeds.
   - The hunt's spread is the species roll; nothing in the encounter LCG can be chosen (Route 3's index 69-75 is set by
     the walk to Pewter). Main97's real gain from the Route 3 Spearow is the Torrent HP for a Center-free Mt. Moon,
     which our carry does not survive (phase 9-10).
   - Potions are the binding resource from Sammy to Brock (Sammy at 40 % cost two played Brock deaths) and at Misty (the
     Route 3 hunt's Potions). The Pewter mart ends with 8 money; trading Awakenings for 2 Potions is -37 s per Misty in
     the simulator if the Awakenings are not needed before Misty: check, then make it a controller param.
   - Played Sammy and Brock deaths (2 in 16, and 2 + 3 in the 22 tutorial resumes) run above the simulator's 1.5 + 1.1 %:
     a fidelity check of Sammy and Brock on the new rules (`pbfid` from `tutorial` and `pewter-gym`).
   - Colton, Greg and James are still 14 menus to Main97's 9 (+41 s); Torrent entries are the only lever and lose on
     deaths. Next: a Brock rule that ends Brock low without a Potion only when the bag has 2+ Potions for Route 3.
0000. New in phase 10 (2026-11-29):
   - Done: the exp before Liam (one Route 1 fight; Rick, the Viridian Center and extra wild fights lose or tie), the Center skip and the stall re-run with the stronger carry (still no).
   - Route 3 out of Torrent: Main97 enters Colton, Greg and James in Torrent; our carry leaves Brock at 40-76 % HP. The Brock / Route 3 entry rules are the next lever (6 menus over his on Route 3).
   - Sammy deaths are the largest early loss (2.7-3.2 % in the simulator, 1 of 12 played): a Sammy rule (Tail Whip? Potion threshold on the observed Poison Sting) is untested.
   - The simulator and the played runs disagree on the size of the gain (tie against -39 s at the Misty median); the Route 4 hunt's spread dominates 12 played attempts. More played seeds, or a played comparison from the `mega-kick` checkpoint with the hunt fixed, would separate them.
   - Calibrate `wild_turn_s` on the Route 4 hunts (it was fitted on Route 1 Tackle fights only).
000. New in phase 9 (2026-11-29):
   - Torrent through Mt. Moon needs Main97's level: our carry is Lv 7 at Liam and Lv 12 at Colton (his 8 and 13).
     The cheapest exp before Liam is the lever (the Route 1 fight with Bubble, not Tackle; Rick; a forest fight after
     Bubble); then re-run the Center skip and the stall (`center_below`, `stall_below`).
   - The level-up push out of Torrent (Main97 stalls before a level-up) is not observable in `Obs` (no exp bar);
     add the exp bar if the stall comes back.
   - Played p5 Route 4 + Cerulean is 173 s median against the simulator's; recalibrate `cerulean` (mart skipped)
     and `pewter-mart` (+5 s was a guess) from `pbtor-p5-s81..92`.
   - Done in phase 9: the Cerulean mart (moved to Pewter), the lab stage (calib v7), Mt. Moon thresholds and the
     Center skip (kept: heal), a Torrent Brock (no gain). The hidden second Rare Candy stays: Main97 takes it too
     (both runs eat two candies in the Cerulean Center). The Route 3 Spearow hunt before the Center was not built:
     without the Center skip it only moves the hunt (same rate, Lv 6-8 against 8-12, both catchable from half HP).
00. New in phase 8 (2026-11-29), ranked by the gap table:
   - Fights after Brock in Torrent (Main97's way): 20 more menus than the WR from Brock to Misty. Next levers in
     the simulator: Mt. Moon trainers' own Potion thresholds (they share `battle_potion_below` /
     `trainer_heal_below` with Brock and Misty), the Mt. Moon Center skip with enough Potions (Main97: "Center skip
     needs ~6 potions"), a Brock entry in Torrent without poison (Liam's damage, no `brock_heal_hp` Potion).
   - The Spearow hunt on Route 3's east grass (x 33-47, y 11-16, beside the path after James) before the Center
     heal, instead of Route 4 after it: same encounter rate, weaker Spearow, damage healed free. Needs the
     controller's hunt to start there (its pacing pairs are picked near the player, `dex::pace_pairs`).
   - The Cerulean mart (26 s) and the hidden candy (43 s with the second candy) before Misty: both are old
     controller decisions or earlier optimiser picks; re-check them against the Misty death rate.
   - The simulator's lab stage: the lab is now played with menus (2 whips, about 5 menus); recalibrate the
     `rival-lab` base and check the lab's turn time against `turn_s` (played lab section 72 s median).
   - Colton deaths rose to 0.7 % with the lower Route 3 thresholds; a Weedle Poison Sting rule (heal on poison
     plus HP) may buy them back.
0. From phase 7 (2026-11-28):
   - Done 2026-11-29: the Robin detour was a field-poison whiteout (phase 8, Fixes 1).
   - The Route 1 fight makes Brock deadlier in the simulator (1.7 -> 5.3 %) and kills 0.8 % on Route 1: find
     out why before trusting either number.
   - Done 2026-11-29: the lab battle is playbook-driven and whips twice (phase 8, Fixes 2-3).
   - A poisoned carry at 18/48 HP did not heal against Miguel's Koffing and died (s44): a Potion rule on
     poison plus HP, if the simulator finds it worth a menu.
   - The controller's Route 3 hunt walks most of Route 3 first, and two of four played ones ended in
     field-poison faints (the hunt walk may lack the field-poison guard): unused now; check before any Route 3
     hunt.
   - The simulator's hunt is 80 s against 62 s played: more played hunts, or an encounter-rate check.
1. Done 2026-11-28 (fidelity, above): per-fight replays agree; the arrival state was wrong. Route 3 / Mt. Moon
   trainers and the wild battles are replayed too (phase 7: all inside). The p3-s1 Misty group sits just
   outside its interval.
2. Brock to Misty: done in part (`p2-misty`, results above). Next: the Mt. Moon Center (`center_below`
   probes lost in the simulator, but played runs arrive with 10 Potions), Route 1-2 wild fights back for
   Liam, a Misty Potion rule on the observed foe move (the new battle text), the Spearow after Misty.
3. Done (phase 7): Spearow is required before Misty, and 100 % of the attempts that go on own one.
3a. Done (phase 7): the lab rival loss is survivable (assumption 7); the controller was wrong; the playbook
   resets on it.
4. Tier-1 gaps: mGBA's TID differs from his. Done 2026-11-28: the last turn's battle text (moved first,
   crits, misses, super / not very effective) is read from RAM and filled by the simulator. No rule uses
   it yet; the simulator and tier 1 differ only on `last` right after a send-out. The Magikarp
   salesman soft-lock is fixed (`settle` mashed A on an unheld field beside him; regression case
   `pbook-p4s5-route3-center`).
5. Optimiser: two passes, more attempts per candidate (objective noise is about 10 %), the reset rules
   on objective (a) once the post-Misty model is better than the old one.


## The renderer (`playbook/render.rs`, `playbook/simplify.rs`, 2026-11-30)

`playbook.md` is the route as a runner reads it (human request, NEXT.md REDESIGN): setup, then one compact
section per stretch, the damage facts, no walking paths, about 120 lines (297 before). Only the rendering
changed; the JSON and the engine are as they were.

- **Disabled rules disappear.** The optimiser switches a rule off with a threshold no run meets (`Lv <= 0`,
  `HP <= 0 %`, `HP >= 110 %`, a poison walk to 99 HP). `simplify.rs` folds conditions on the *domain* of
  observations a run can produce: our lead is alive (1 <= HP <= max HP <= `hp_max`, the carry's species at
  `level_max` with IV 31 and 255 EVs), `level_max` = the highest planned level + 5, the starter is an
  accepted one (IVs, nature), and battle-only facts are false in the field. A rule list keeps only rules
  that can be the first match (false conditions go; so does a rule whose condition implies an earlier one's;
  an always-true rule ends the list). `simplify::tests::agrees_with_the_engine` checks every condition, rule
  list (`Engine::first`, `Engine::field_action`) and encounter chain (`Engine::encounter`) of the committed
  playbook against the engine on random observations of the domain, also with every parameter at 0, x1.1 and
  x100; a deliberately wrong fold fails it.
- **A no-op still stops.** `field_action` returns the first matching rule even when it does nothing (a poison
  walk down to more HP than the carry has), so the rules after it do not run. `playbook.md` says so
  ("if poisoned: nothing (stay poisoned)") and drops the unreachable Antidote after it. Finding: with
  `liam_steer_hp` 99 (meant as "off"), a carry poisoned at Liam gets **no Antidote and no Potion** before
  Liam (the rule list is walk, Antidote, Potion); the same holds at Brock after the walk to 11 HP. That is
  the engine's behaviour today; the notes file lists it. Strategy is not changed here.
- **No repetition.** A heal rule that every battle of a section starts with (two or more fights) is said once
  ("In every battle, first: if HP <= 20 %: Potion"); one every foe of a trainer starts with, on the trainer's
  line. Rules compare by their rendered text, so two parameters with one value are one rule. Wild species with
  the same action are one line; a site where everything runs is one line; trailing runs are dropped.
- **The why moves out.** Rule notes, section notes, citations, simulator numbers, rules that are off (with
  their parameters) and the parameter table go to `playbook-notes.md`, keyed by section and by the rule as
  `playbook.md` words it; one rule with one note on several foes is listed once. `playbook.md` keeps a note's
  first sentence without parentheses when it is short and not evidence (no "Main97"): "Repel on.".
- **Game names.** `render::game_name`: "Water Gun", "Potion", "Poké Ball", "Nidoran♀", "Swimmer Luis",
  "Route 3", "Mt. Moon B2F"; route choices as places ("Mt. Moon Center: go."). `render::act_label` is the same
  for the controller's decision log (the review video's chat).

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
