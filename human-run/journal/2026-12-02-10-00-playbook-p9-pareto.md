# 2026-12-02 playbook p9: one candidate for both objectives? The Pareto table and the exchange rate

Branch `worktree-agent-a9953e38464471ecc` (human-run merged first). Scope: power-on to Misty. The human was away;
assumptions at the end. Tables: `human-run/playbook/DESIGN.md` phase 13.

## 1. p9 and the optimiser pass

`human-run/playbook/p9-misty.json` (rendered `p9-misty.md`): sell TM39 (¥1500; `items.json` price 3000, half at
`item_menu.c:1933`), Potions to 12, no forest item ball, p7's thresholds. The worst-case purse after the mart is 358,
+360 on Route 3 = 718, so the ¥500 Magikarp (`Route4_PokemonCenter_1F/scripts.inc:1`) is always paid: 14 of 14 played
(p7 3 of 14).

Threshold optimiser (n 4000, seed 31, bag fixed; new `--by-b` descends on (b) and prints (a) too):
- (b): Sammy 0.4, Brock 0.4, Misty 0.6, Route 3 0.2 (`p9b`), 2 394 -> 2 387 (noise).
- (a): Sammy 0.2, Brock 0.3, Misty 0.4, Route 3 0.1 (`p9a`), 180 -> 169 h with deaths 5.4 -> 14.7 %.

## 2. Pareto table (sim n 10 000 seeds 21 / 41; played seeds 81-96)

| | p7 | p9 | p9b | p9a | p8 |
| --- | --- | --- | --- | --- | --- |
| (a) WR+20m | **192.2 / 190.8 h** | 201.3 / 205.9 | 206.1 / 215.1 | 193.9 | 219.1 / 238.8 |
| (b) s per Misty | 2 410 / 2 408 | 2 392 / 2 392 | 2 387 / 2 388 | 2 573 | **2 383 / 2 379** |
| sim deaths | 6.3 / 6.5 % | 5.0 / 5.3 % | 4.3 / 4.6 % | 14.5 % | **3.0 / 3.0 %** |
| sim Misty p50 | **30:42** | 30:57 | 31:05 | 30:36 | 31:23 |
| played Misty end, median | **28:37** | 29:32 | | | 29:48 |
| played deaths | 2 / 16 | 2 / 16 | | | **0 / 16** |

p9 is between p7 and p8 on every row: no candidate wins both. Played p9 (`pbp9-p9-s81..96`) equals p7 up to the mart
(same frames at Brock's end, the same deaths: s81 Sammy, s92 Brock); paired against p7 +5.5 s median, +39.6 mean (sd
82), against p8 -19.3 median, -23.5 mean (sd 99). After the mart the hunts differ (the sale and the Magikarp move the
frames), so 14 pairs carry a 22-26 s standard error. Section costs against p7 (played medians): mart +7, Route 3 +7,
Mt. Moon Center +12 (the Magikarp), Misty +14. `play-verify` passes on `pbp9-p9-s84` and `s94` (17 checkpoints).

p7 skips the Magikarp the old post-Misty model owns; charged its 6.3 s, p7 is still best on (a) (196 / 197 h).

## 3. Why (a) and (b) diverge

`pbsim --rung WR+20m --exchange` (`compose::exchange`): shift every Misty beater by +-10 s, and move 1 % of attempts
from "beat Misty" to "died at Misty".

- (b): a second is a second, a point of death 25-27 s. **1 pp = 26 s.**
- (a) at WR+20m: a second is 0.31-0.63 % of EHT, a point of death 0.37-0.44 %. **1 pp = 0.6-1.4 s.**
- (a) at WR+40m: 1 pp = 10-18 s.
- The candidates trade at **12-13 s per point** (p8 against p7: +41 s for -3.3 pp; p9: +15 s for -1.3 pp).

(a) makes death almost free because the post-Misty part is 65 % of all wall time and only ~1 % of Misty beaters finish
under WR+20m: losing one costs ~1 % of a success, while every second at Misty moves all of them towards the target
edge (the tail of ~100 old trajectories; the slope doubles between seeds 21 and 41). Its own optimum runs to 14.5 %
deaths.

## 4. Decision

No playbook wins both, so `playbook.json` stays `p8-misty` and `p9-misty.json` is committed alongside. NEXT.md states the
trade-off: the human picks the seconds-per-point rate (or the objective), then p7 (rate < 12) or p8 (rate > 12).

## Assumptions made

- p9 has no forest item ball (the task's "Potions up to 12" names only the sale and the top-up; the ball is +8.7 s).
- "Route 3 threshold" is `route3_potion_below` (in-battle Potion on Route 3), not the end-of-route heals.
- The death in the exchange rate is placed at Misty's battle (the most pre-Misty wall lost); earlier deaths are even
  cheaper under (a).
- Played p9 runs used the frozen binary built at the merge (`pbp9-bin`); the later code changes (`--exchange`,
  `--by-b`) touch only `pbsim` printing, not the controller.
