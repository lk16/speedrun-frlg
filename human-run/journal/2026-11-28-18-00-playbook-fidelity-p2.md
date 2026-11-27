# 2026-11-28 playbook fidelity and p2-misty

Branch `worktree-agent-a4d395acfca4cdfd2` (human-run merged in at the controller fixes). Details and tables:
`human-run/playbook/DESIGN.md` ("Fidelity", "Results (2026-11-28)").

## Task 1: why the simulator killed 64 % before Misty

- New tooling: the controller logs every playbook battle's starting state (`pbstart`) and the lead's HP
  at `battle over`; `frlg-human pbfid <stderr logs>` replays each played fight 1000 times in the
  simulator; `human-run/playbook/tools/fidelity.py` compares (Wilson 95 %, duplicates dropped).
- Emulator samples: the played runs' checkpoints `tutorial`, `pewter-gym`, `cerulean` resumed with seeds
  2000-2059 (Random() runs every VBlank, `decompiled/src/main.c:411`, so input jitter changes the RNG).
  1074 distinct played fights.
- Result: Sammy 0.947 / 0.958 (emu / sim), Liam 0.987 / 0.981, Brock 0.966 / 0.981, Misty 0.809 / 0.799.
  19 of 20 per-state groups inside the interval. **The battle engine was right.**
- **Mechanism: the arrival state.** The controller eats the Mt. Moon 1F Rare Candy after the Cerulean
  Center (`MtMoon_1F/map.json:170`, `pokemon.c:4164-4171`); the simulator did not, so its arrivals fought
  Starmie at Lv 18 without Bite (45 % won). Also removed: a Persim Berry and a Potion top-up the played runs
  never had. calib v2.
- Bug fixed: `ram::read_mon` read a party mon decrypted in place as garbage (exp 3747468438).
- The played "4 of 4 beat Misty" was luck: the emulator loses 19 % from those states.
- Before / after (playbook unchanged, 10 000 attempts, seed 21): death before Misty 64.0 % -> 40.2 %
  (Misty 49.7 -> 25.8 % of attempts); (b) 13 664 -> 6 191 s per Misty; (a) 1138 -> 559 h.
- Re-optimised on the old structure: Mega Kick on Staryu, grind only at Lv <= 17, no Spearow hunt,
  Misty reset 36:40: (b) 2 908 s, Misty beaten 73.5 %, (a) 193.7 h.

## Task 2: p2-misty

- Robby optional (controller `early::pb_skips`), the hidden Cerulean candy (18, 7) as a playbook
  decision (`cerulean_hidden_candy`; controller `pb_hidden_candy`, sim `StageCal::hidden_candy`, 28 s
  measured), no grind, no hunt, no wild fights, Mega Kick on Staryu. calib v3 (Robby's 41.9 s only when
  fought; mt-moon-1f base 37.6 s, measured).
- Simulator: (b) 2 585 s per Misty, Misty beaten 82.6 %, deaths 17.4 % (Misty 4.3 %), Misty p50 30:43;
  (a) 176.6 h at WR+20m.
- Played from power-on (`pbook-p5c-s11..16`, merged controller): Misty at **27:53, 28:50, 28:53, 29:51**
  (s16, s14, s12, s13); Brock to Misty 14:21-16:31 (Main97 13:20; the old playbook took 16-19 min played).
  s15 lost the lab rival and the controller ended it (open item: the simulator continues there); s11 was
  killed mid-run by the session's process cleanup, not by the game.
- Earlier played variants: `pbook-p5a` (Robby skipped, no hidden candy): s4 reached Misty at Lv 18
  without Bite and died; s1, s3 soft-locked at the Magikarp salesman (fixed since on human-run).
  `pbook-p5b` (Robby skipped, hidden candy): s7 29:16, s8 33:33; s5, s6 soft-locked (old binary).

## Assumptions made

- The emulator's input-timing seeds give independent RNG states at each fight (all 35-75 battles per state
  were distinct turn sequences).
- Rare Candies are fine for the human (hidden items are ordinary pickups; the controller's plan already
  ate the Mt. Moon one).
- The Spearow for the Farfetch'd trade can be caught after Misty (23 % own one at Misty now).
- Robby's skip cost (41.9 s) and the hidden candy's (28.2 s) come from one played resume each.

## Next

See DESIGN.md "Open": Mt. Moon Center skip, Route 1-2 fights for Liam (sim Liam deaths 7.6 %), Misty rules
on the new battle text, lab-rival loss handling, replays of the Route 3 / Mt. Moon fights.
