# 2026-11-27: Main97's title-press target (frame 2640, wild seed 51591)

Branch `worktree-agent-adefb8402954165cc` (merged `human-run` at 72dada71). Findings:
`video-analysis/main97-target-frame.md`. LeafGreen, tier 1 plus the 11-07 and 11-10 stream videos.

**Result.** Main97 presses A on the title at our **frame 2640** (power-on, no input), which is 13.68 s (817
frames) after the title fade-in. On his hardware this gives wild seed **51591** (TM1 2708). mGBA gives TM1
2646 at that frame, so seed 42534. With his seed:

- His walk: **1** encounter from New Game to Sammy, a Route 1 encounter on the third crossing.
  It came 14 s into the crossing, on entering the x 16, rows 14-17 band, and it was the same in 6 of 6 hit
  runs checked on 11-07 and 11-10.
- Our grass-avoiding walk (`walk_grass_cost` 400): 1 with P = 0.9995.
- The controller's current walk: 3 (P 0.93).

Confidence is high, because the two evidence lines are independent and meet 62 CPU cycles apart.

## What was done

1. **Emulator timeline.** New subcommand `encounter_seed boot` prints the mean screen colour per frame. The
   title fades in on frame 1917. An A on frame d starts the white fade on d + 94 (the cry, then 90 frames,
   `title_screen.c:708-727`).
2. **60 fps video timing.** All 153 presses in `main97-title-press-events.tsv`: the interval from the title
   fade-in to the white fade. New Game presses read 13.683 s (29 times) or 13.667 s (8 times), and never
   anything else. That is the two-value reading of N = 817 GBA frames, so **d = 2640**. Resets spread to
   13.650 s and 13.700-13.717 s, which is ±1-2 frames. The game segments of his boot match the emulator to
   within 0.03 %. His capture shows the BIOS logo twice, which explains the extra ~4.5 s in "reset to title".
   The earlier estimate of about frame 2800 counted the white fade as the press.
3. **Encounters (hit runs).** Contact sheets every 2 s, from the lab to Sammy. Haiku read most of the runs, I
   read one. Pattern in every continuing run checked: Route 1 crossings 1 and 2 have 0 encounters, crossing 3
   has 1, 14-15 s in, in the north half (Pidgey Lv3 in one run, Rattata Lv3 in another), and the forest to
   Sammy has 0. Species and level do not carry the seed: they come from the global `Random()`
   (`wild_encounter.c:73,172`).
4. **Seed match.** New `human-run/tools/seed_match.py` gives the exact P(hits per map segment = observed) for
   all 65 536 seeds.
   - On `path-grass400-s7.json`: **51591 scores 0.998**, the next seed 0.077 (64965, which no TM1 value
     reaches), and every other seed 0.0004 or less.
   - On a hybrid path (the controller's first crossing, then grass400): 51591 scores 0.997.
   - On `grass3000` (less forest grass), 899 and 12712 also fit the counts. Their Route 1 hit lands on the
     middle or south block, not where he gets it, and their TM1 values lie 6 000 or more cycles from
     frame 2640's.
   - On the controller's path, no seed gives 0 forest encounters (72 forest checks), so his forest line has
     much less grass than our controller's.
5. **TM1 cross-check.** Seed = `LCG1(LCG1(tm1)) >> 16`. The first `Random()` sets the save-block offset
   (`load_save.c:75`) and the second seeds the wild LCG (`new_game.c:103`). 51591 needs tm1 = 2708, and mGBA
   reads 2646 at frame 2640. Neighbouring frames differ by 12 000-20 000 in TM1.

## Consequences for the plan

- Adopt his frame and seed. Press at 44.20 s from power-on, or 817 frames after the title fade-in. In the
  simulator, write seed 51591 directly (`encounter_seed poke`). A frame-2640 press in mGBA gives 42534.
- The journal's frames 2013, 3327 and 11555 are mGBA-only. Under a guessed constant +62-cycle hardware offset
  they would give 4.7, 4.0 and 5.1 mean encounters on the grass400 path. One calibration point cannot show
  whether that offset is constant.
- He walks a low-grass forest line. Our grass400 path reproduces his counts, and the current controller path
  does not. Prefer `walk_grass_cost` 400 or a tighter line.
- Tier-2 BizHawk shares mGBA, so it would also give 42534 at frame 2640. The human-run simulates a human on
  hardware, so poking the hardware seed is the honest model.
- The starter manip uses TM1 too (naming screen, `naming_screen.c:428`). The same mGBA-versus-hardware
  cycle gap may move the starter table. Not checked.

## Not done

- His exact tile path was not traced. The match uses our grass400 path as a stand-in.
- Only the 11-07 and 11-10 streams were checked. Other days may have a different target.

## Tools and data

- `crates/frlg-human/examples/encounter_seed.rs`: `boot` subcommand.
- `human-run/tools/seed_match.py`: `segs`, `match`, `frames`.
- `human-run/video-analysis/data/main97-title-press-60fps.tsv`.
- The contact sheets stayed in the scratchpad and are not committed.
