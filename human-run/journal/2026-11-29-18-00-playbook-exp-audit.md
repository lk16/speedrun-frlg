# 2026-11-29 playbook p6-misty: the exp audit, the Route 1 fight, Torrent levers re-run

Branch `worktree-agent-a39e4b21c30d72d86` (human-run merged in first). Scope: power-on to Misty. The human was
away; assumptions at the end. Tables: `human-run/playbook/DESIGN.md` "Exp audit (phase 10)".

## 1. Exp audit

`Cmd_getexp` (`decompiled/src/battle_script_commands.c:3166,3233-3235`): expYield x level / 7, x1.5 for a trainer;
catches pay nothing. Every played p5 attempt carries the same exp into every fight (no wild KO before Misty). Main97's
levels at each fight (`video-analysis/main97-torrent.md`) bound his extra wild exp X; the videos give it exactly:

- WR (FireRed): two Route 1 Rattata (Lv 2, Lv 3) on the first crossing, video 220-284, 3 Tackle menus each: X = 40.
- S18417 (LeafGreen): one Pidgey Lv 3 on the **third** crossing (video 8780-8800, "gained 23 EXP. Points!"): X = 23.
  That is our seed 51591's one encounter, which p5 runs from.

Our carry ends Brock at 1247 exp, 14 short of Lv 13 (1261): Water Gun arrives inside Colton instead of at Brock's
end. Any Route 1 KO (15-39 exp) closes it. The gap runs Liam -> Greg only; from James on our levels equal his, so the
phase-9 reason for keeping the Mt. Moon Center ("a level behind") was wrong: it is HP and Potions.

## 2. Cheapest exp, priced

- Played resumes (12 seeds, `pbexp-c0` / `pbexp-r1` / `pbexp-r1c` from `deliver`): fighting the encounter costs
  +18.6 s and saves 37.7 s on Route 3 (Colton 7.3 -> 5.2 turns): -21.9 s at the Mt. Moon Center. A Viridian Center
  heal after it (+19.9 s) loses the Torrent entries on Route 3 and is +39 s.
- Simulator: two bugs found (wild levels one too high half the time; wild menus priced at the trainer `turn_s`).
  After them the fight is a Potion problem (Sammy's poison walked down to 3 HP, no Potions left for Liam and Brock).
  A forest-exit Antidote rule and re-optimised early heals make it a tie with p5 in the simulator.
- Rick (133 exp) loses (+24 s at the p50, more deaths); more wild fights are unnecessary (one KO suffices).

## 3. Torrent levers with the stronger carry

`pbsim --opt` from p6: the Mt. Moon Center skip still loses (Misty beaten 83 against 89 %, Miguel 3.4 % deaths); the
Caterpie stall, Route 3 / Mt. Moon heals and Brock in Torrent are flat. Nothing adopted.

## 4. Scores

| | p5-misty | p6-misty |
| --- | --- | --- |
| (b) wall s per Misty, sim n 10 000 seed 21, calib v8 | 2 480 | 2 470 |
| (a) EHT at WR+20m | 198.4 h | 199.0 h |
| played, seeds 81-92 | 12 of 12 | 11 of 12 (s91 Sammy death) |
| played Misty battle end median | 29:24 | 28:45 |
| gap to the WR | +82 s | +44 s |

Played attempts: `pbexp-p6-s81..92` (s92 stopped in Cerulean on a controller bug, the Rare Candy loop; fixed and
replayed from `mega-kick` as `pbexp-p6fix-s92`, which beat Misty).

## Assumptions made

- The WR and S18417 Route 1 fights stand for his practice; other runs were not read.
- s92 is counted through its replay from the `mega-kick` checkpoint (the prefix is identical; the bug is in the
  Cerulean candy step after it).
- `sammy_heal_hp` 10 against 14 / 17 is a tie in the simulator (2 470 / 2 470 / 2 480); the optimiser's 10 is kept.
- `wild_turn_s` is fitted on Route 1 Tackle fights and applied to every wild battle (hunts included).
- The `early-r0` optimiser (early heals without the fight) and the `tor-e0` Torrent optimiser on p5 were stopped by
  PID before finishing; the p5 comparison uses p5 as committed plus single probes.
- Commits use the existing author identity (Claude) through environment variables; the git config was not changed.
