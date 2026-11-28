# 2026-11-30 playbook p7-misty: Main97's Spearow, the encounter LCG, Sammy, Route 3 in Torrent

Branch `worktree-agent-ab5f663f7ef71eb1b` (human-run merged first, and again at 5c509a60). Scope: power-on to Misty.
The human was away; assumptions at the end. Tables: `human-run/playbook/DESIGN.md` phase 11.

## 1. Where Main97 catches his Spearow

Read off the WR (video 1112-1148) and stream run 18417 (video 9524-9628), down to one running tile per cell
(`video-analysis/main97-spearow.md`): Route 3's middle grass, entered from James's spot right after his fight, a loop
of 11 (WR) and 15 + 4 (S18417, a Mankey first) grass steps; Lv 6 Spearow, in Torrent at 13/40, one Tackle to half the
bar, then balls (1 and 2), no Potion, no Center heal after. Not the east patch beside the Route 4 exit.

## 2. The hunt's variance

The rate test uses a private LCG seeded at the title exit (`wild_encounter.c:302-307,661-671`): with seed 51591 every
test's outcome is fixed; only the gates (`Random()`) and the species roll are random. `play-inspect` prints the LCG
index: 69-75 on Route 3 (its walk makes no test), 341-357 at the Route 4 hunt. From those, the model reproduces the
played check counts of 46 of 47 Route 4 and 11 of 11 Route 3 hunts (`tools/hunt_lcg.py validate`). The simulator had a
fresh cooldown every check (about 95 checks an encounter, against 10); fixed, with the played indices (calib v9).
The spread that is left is the species roll (geometric, 35 %).

## 3. Route 3 hunt, priced

Built in both executors (hunts after a trainer). Simulator: a tie with the Route 4 hunt once gated on HP >= 18 (the
Potions spent at low HP after James are missing at Misty otherwise). Played, 11 paired resumes from `pewter-mart`:
Misty start -23 s mean. A cap-and-reset rule loses (the hunt is memoryless). Throwing at full HP loses badly.

## 4. Sammy

The carry is Lv 6 at Sammy in every attempt (Tackle only; Bubble at 7). One Tail Whip, Potion at 30 %, at 8 HP when
poisoned: sim Sammy deaths 3.2 -> 1.5 %. 40 % was better in the simulator but cost two played Brock deaths (no Potion
left) in 11 tutorial resumes.

## 5. Route 3 in Torrent

Main97's HP path (walk Sammy's poison down, no heals to Route 3): sim deaths 29 %, played 3 Brock deaths in 11; where
it lived, Colton-James -19 s. Rejected.

## 6. Scores

| | p6-misty | p7-misty |
| --- | --- | --- |
| (b) wall s per Misty, sim n 10 000 seed 21, calib v9 | 2 447 | 2 434 |
| (a) EHT at WR+20m | 184.0 h | 173.4 h |
| played from power-on, seeds 81-96 | 15 of 16 | 14 of 16 (s81 Sammy, s92 Brock) |
| played Misty battle end, median | 29:11 | 28:37 |
| gap to the WR | +69 s | +36 s |
| paired, 13 seeds | | -43 s median |

Played attempts: `pbhunt-p7-s81..96`; p6 counterparts `pbexp-p6-s81..90`, `pbexp-p6fix-s92`, `pbhunt-p6-s93..96`. Arms:
`pbhunt-a6` / `a7` (from `pewter-mart`), `pbhunt-b7` / `t7` (from `tutorial`, p7 with Sammy at 40 % / the Torrent
package).

## Assumptions made

- A resume with the source run's seed replays it exactly up to the first changed decision (checked: `pbhunt-a6-s81`
  ends on the original's frame), so same-seed arms are paired.
- The p6 Misty median is recomputed on 15 seeds (29:11, +69 s); phase 10's 28:45 used 11. The +36 s for p7 is on 14.
- The Route 3 hunt's `hunt_detour_s` is 0 (the played walk to the grass is 1.5 s and the hunt's own clock counts it).
- `hunt_check_s` 0.30 s is the controller's pacing (turn + step); Main97 runs loops, which is faster per check.
- The Potion-supply probe (12 at Pewter) ignores money; the played marts end with 8 money, so it is not a rule.
- Commits use the existing identity (Claude) through environment variables; the git config was not changed.
