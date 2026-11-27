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
| last turn: who moved first, our and the foe's move names, crit dealt/taken, miss dealt/taken | the battle text |
| turns this foe has been out, our menus answered, balls thrown | the human counts them |
| bag counts, money, owned species | bag, trainer card, Pokédex |
| run timer (seconds since New Game) | the timer |
| starter nature and IVs | known from the reset (the manip tool) |
| trainer ID | read in the bedroom (trainer card) |

Absent by construction: RNG state, damage rolls, the foe's exact HP, the AI's choice, the next
encounter, anything about the future. There is no lookahead: a rule is a pure function of `Obs`.

"Super effective" is not a field: it follows from the move and the foe's species (static data), so
a rule that needs it names the move and species directly.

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
  status / level / turns, the foe's last move, moved first, crits, misses, bag, owned, timer, level,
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
   guard against poison faints, which trainers the walk cannot avoid. The simulator mirrors them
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
Not read from RAM yet: who moved first, crits, misses (`TurnObs` fields stay false; no rule may use them
until they are).

### Simulator (`playbook/simx.rs`, `frlg-human pbsim`)

- Battles: `battle::fight_policy`, a hook added to the battle engine's turn loop: the engine (trainer AI,
  damage, status) plays the foe; every player action comes from the playbook engine through an `Obs`
  built from the simulator's state (the foe's exact HP only becomes the bar). A ball or a run leaves the
  fight; a failed throw resumes it with a turn in which only the foe acts.
- Exp after the battle (approximation: the game levels up at each faint, so a level-up move learned
  mid-fight, Bite at 19, comes one fight late in the simulator).
- Time per stage: `calib.json` base (walking, text, fixed intros) + `turn_s` per action menu +
  `wild_s` per wild battle + `throw_s` / `catch_end_s`, measured on played runs (`tools/calib.py`).
- Encounters: seed 51591 fixes the pre-Sammy count (1 on the third Route 1 crossing); after Sammy a
  per-check model at the map's rate (`calib.json` checks, guesses set low by the played runs).
- Starter: the TID procedure and the press probabilities (assumptions 2, 4, 5).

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
- **Phase 5 (2026-11-27)**: `pbsim --opt` (coordinate descent with common random numbers).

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
