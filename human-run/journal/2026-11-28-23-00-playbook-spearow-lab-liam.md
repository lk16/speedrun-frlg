# 2026-11-28 playbook p3-misty: Spearow required, the lab loss, Liam, Route 3 / Mt. Moon fidelity

Branch `worktree-agent-abb13d2f6f677afde` (human-run merged in at 9410d340). Details and tables:
`human-run/playbook/DESIGN.md` (assumption 7, "Fidelity on Route 3, Mt. Moon and the wild battles", "Results
(2026-11-28, p3-misty)", Open item 0). The human was away; the assumptions are listed at the end.

## 1. Spearow before Misty (hard requirement)

- Rule (observable): catch the first Spearow met on Route 3 or 4 (Tackle while the bar is above 50 %, then up
  to 5 Poké Balls; a Potion in the catch at 25 % HP). If none is owned after the Mega Kick tutor, hunt the
  Route 4 grass (a Potion first at 30 % HP, up to 600 s). None by the end of Route 4 resets. Route 4 is a new
  section (`route4`, until `mega-kick`) so the reset fires right after the hunt.
- Catch maths: catch rate 255 (`species_info.h:618-627`); `Cmd_handleballthrow`
  (`battle_script_commands.c:9549-9556`) gives a Poké Ball 34 % at full HP, 79 % at half, certain from 30 %.
- Where: Route 4. The controller's Route 3 hunt walks most of Route 3 first (17 000 frames "walking there";
  about 120 s of detour) and 2 of 4 played Route 3 hunts died to field poison afterwards (`pbsp-h3-s35..38`).
- Result: Spearow owned by 100 % of the attempts that go on (sim: 6 in 10 000 reset without one; played 10 of 10
  and 4 of 4 earlier). Cost: +83 s at the Misty p50 in the simulator; played hunts 43-117 s, mean 62 s, plus
  8 s of detour.
- New code: `CatchPlan.rules`, `Hunt.pre`, zero-budget hunts skipped in both executors, `calib.hunt_detour_s`.

## 2. The lab rival loss

- Decomp: `trainerbattle_earlyrival ..., RIVAL_BATTLE_TUTORIAL` (`PalletTown_ProfessorOaksLab/scripts.inc:442`);
  `RIVAL_BATTLE_TUTORIAL` = 3 includes `RIVAL_BATTLE_HEAL_AFTER` = 1 (`include/constants/battle.h:72-73`), so a
  loss heals and continues (`battle_setup.c:905-915`), with no prize money paid (`battle_main.c:3781-3787`).
  The simulator was right, the controller wrong.
- Controller: `fallback_battle::battle_inner` records the loss (`PbRun::lost`) instead of a death. Replayed seed
  15 (`pbsp-lab-s15`): lost, healed, Route 1 at 20/20 HP.
- New `Cond::Lost` and `Obs::lost`; the lab section resets on a loss when `lab_loss_reset_s` <= the timer.
  Going on never beat Misty (0 of 696 simulated losers: no rival exp, Lv 6 without Bubble), so it resets.

## 3. Liam deaths

- About 670 of the 758 simulated Liam deaths (7.6 %) were lab losers. With the lab reset: 0.9 %; with Liam's
  in-battle Potion at 45 % HP (was 30 %): 0.6 %.
- Rejected by the optimiser: a Route 1 fight (Brock deaths 1.7 -> 5.3 %, open), Rick, forest fights, a higher
  pre-Liam heal.

## 4. Fidelity on Route 3, Mt. Moon, wild battles

- 10 played attempts from power-on with the final playbook (`pbsp-p3-s41..50`): all 10 beat Misty, at 28:48 to
  32:10 (median 31:05).
- 360 resumes (10 states x 3 checkpoints x seeds 2000-2011), 1150 distinct played battles, `pbfid --wild`.
  Trainers pooled: all inside the emulator's 95 % interval; per state 59 of 60 (miss: s44 Miguel, 1 death in
  12, an 18 HP faint to Koffing). Spearow catches: caught 0.945 emulator, 0.934 simulator, balls 1.06 / 1.10.
- Found: the walker's Lass Robin detour on Route 3 (12.5 % of walks, +158 s each), not modelled (open).
- Calib v5: a wild battle run from costs 8.7 s (13 played hunts), not 19 s.

## Scores (simulator, n 10 000, seed 21, WR+20m)

| | before: p2-misty (as committed, calib v3) | p2-misty, same sim (calib v5) | after: p3-misty (calib v5) |
| --- | --- | --- | --- |
| (b) wall s per Misty beaten | 2 585 | 2 561 | 2 607 |
| Misty beaten / deaths / resets | 82.6 / 17.4 / 0 % | 82.8 / 17.2 / 0 % | 83.2 / 9.5 / 7.4 % |
| time at Misty p10 / p50 / p90 | 29:30 / 30:43 / 32:04 | 29:13 / 30:26 / 31:50 | 30:23 / 31:49 / 33:41 |
| (a) EHT at WR+20m | 176.6 h | 165.2 h | 248.7 h |
| Spearow at Misty | 22.8 % | 21.5 % | 100 % |

Played time at Misty: before (p5c) 27:53, 28:50, 28:53, 29:51, 33:36; after (p3) 28:48 to 32:10, median 31:05.
(a) is worse because the post-Misty model rewards the Misty time steeply and p2's (a) never paid for its
Spearow; it is not like for like.

## Assumptions made

- "Continues past Misty" is enforced at the end of Route 4: an attempt without a Spearow there resets, since no
  grass the route walks between there and Misty has one (Cerulean City has water and fishing tables only, `wild_encounters.json` `sCeruleanCity_LeafGreen`).
- The 600 s hunt budget never binds (simulated hunts are 80 s on average); the reset covers running out of balls.
- The lab-loss knob is a timer threshold (`lab_loss_reset_s`) so the optimiser can move it; 0 means always reset.
- The Route 3 hunt's two field-poison faints are a controller matter (unused now), not a human risk.
- (a) differences of under about 10 % are noise (53-94 successes per 10 000).
