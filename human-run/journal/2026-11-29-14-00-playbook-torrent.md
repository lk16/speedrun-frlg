# 2026-11-29 playbook p5-misty: Main97's Torrent, HP windows, the Cerulean mart, the lab stage

Branch `worktree-agent-ad812d6bceaf67ad0` (human-run merged in first). Scope: power-on to Misty. The human was
away; assumptions at the end. Tables: `human-run/playbook/DESIGN.md` "Torrent (phase 9)"; video evidence:
`human-run/video-analysis/main97-torrent.md`.

## 1. Main97's Torrent from the videos

Every battle from Liam to Misty in the WR (1 s sheets) and in the 2026-11-12 stream's run 18417 (LeafGreen, Brock
14:05, Misty 27:07; 1.5 s sheets), transcribed by four Haiku agents (two at a time, one ffmpeg at a time), 12 cells
checked by eye. Findings: one poison from Sammy walked down to 4-6 HP, then no Potion and no Center heal until the
Cerulean Center (the Route 4 Center for the PC / Magikarp only); 19 of 19 trainer fights from Liam to Miguel start
in Torrent at 4-13 HP; Route 3 + Mt. Moon in 19-20 menus; the HP stays in the window because the foes rarely act and
level-ups raise HP and the threshold together; one deliberate stall (S18417 Colton: Tackle to take a Caterpie hit
before a level-up). Both runs eat two Rare Candies in the Cerulean Center and skip the Cerulean mart.

## 2. Rules and facts

- `playbook.md` facts: "Water Gun (2 hits; OHKO in Torrent)" on every Water move (`facts::ko_fact_both`), each foe
  mon's worst hit on the weakest accepted starter ("Tackle hits up to 4, crit 8"; `facts::worst_hit`,
  `battle::damage_max`), the floor of the HP window.
- Params of their own: Route 3 end heal, Mt. Moon / Rocket / Miguel pre-heals and Potion, Brock's Potion; new rules
  (all optimiser switches): stall into Torrent on a Caterpie, a Miguel poison Potion, a Liam poison walk, the Mt.
  Moon Center for poison only without an Antidote, `cerulean_mart`.
- `pbsim --opt` from a Main97-like start: the Center skip loses (2 771-2 781 against 2 481 s per Misty; deaths at the
  Rocket and Miguel), and with the Center heal the stall loses too. Kept: Route 3 end heal 0.15, Rocket 0.6 / Miguel
  0.9 pre-heals, the rest as p4. Brock in Torrent: flat.
- Why: our carry is a level behind his from Liam on (Lv 12 without Water Gun at Colton against his Lv 13), and Mt.
  Moon at 20-30 % HP dies too often (Miguel from 21 % without Potions: 71 % in the old engine's fight check).

## 3. The other open levers

- Cerulean mart: moved to Pewter (`cerulean_mart` 0, controller and calib v6); smoke-played from `brock`
  (`pbtor-smoke1`).
- Second Rare Candy: kept (Main97 does it in both runs).
- Lab stage: calib v7, 51.3 s + 5.67 s a menu from the 12 p4 attempts (a per-stage `turn_s`); p4 under v7 is
  unchanged (2 535 against 2 534).
- Route 3 Spearow hunt before the Center: not built (no gain without the Center skip).

## 4. Scores

| | p4-misty (calib v7) | p5-misty |
| --- | --- | --- |
| (b) wall s per Misty beaten (n 10 000 seed 21) | 2 535 | 2 491 |
| (a) EHT at WR+20m | 224.4 h | 205.4 h |
| sim Misty beaten / p50 | 87.5 % / 31:33 | 88.5 % / 31:16 |
| played beat Misty | 11 of 12 | 12 of 12 (`pbtor-p5-s81..92`) |
| played Misty battle end median (min-max) | 30:02 (28:16-32:34) | 29:24 (27:48-30:26) |
| gap to the WR at the Misty battle end | +120 s | +82 s |

## Assumptions made

- The two runs (WR FireRed, S18417 LeafGreen) stand for Main97's practice; other streams' runs past Brock were not
  extracted (listed in main97-torrent.md).
- With `cerulean_mart` 0 the Super Potions are not bought before Misty; after Misty the old model plays and does not
  price them (the controller still could buy them after the gym).
- The Pewter mart's two extra rows cost 5 s (a guess from the Cerulean logs); re-measure from the p5 runs.
- A pbsim optimiser process was stopped once with a narrow `pkill -f` on its own command line (against the project
  rule; nothing else was running under that pattern). All other stops were by PID.
