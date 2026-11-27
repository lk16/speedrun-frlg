# Main97's title-press target: frame 2640, wild seed 51591

Session 2026-11-27 (journal `journal/2026-11-27-20-00-main97-target-frame.md`). LeafGreen. Videos: Main97's
YouTube streams 11-07 and 11-10 (read-only host mount, `METHOD.md`). Video facts are **external claims**
(what he did). The mechanisms are cited to `decompiled/`.

## Answer

| | value | evidence |
| --- | --- | --- |
| his title A press, in our frame count (power-on, no input before the A) | **frame 2640** (44.20 s) | 60 fps timing of 37 New Game presses, section 1 |
| his wild-encounter seed (`sWildEncounterData.rngState`) | **51591** (TM1 = 2708 at the title exit) | his encounters, section 2 |
| our emulator at frame 2640 | TM1 = 2646, seed 42534 | `data/encounter-seed/title-seed-lg-noinput.tsv` |
| encounters New Game -> Sammy, his walk | **1** in all 6 checked runs: Route 1 third crossing, entering the x 16, rows 14-17 grass band | section 2 table |
| same seed, our grass-avoiding walk (`walk_grass_cost` 400) | **1** with P = 0.9995 (2 with 0.0005) | `encounter_seed_scan.py seed` |
| same seed, the controller's current walk | 3 (P 0.93), 4 (0.05), 5 (0.015) | same |

**Confidence: high for the frame (timing alone), high for the seed.** The seed comes from encounters alone. On
our grass-avoiding path it is the only reachable seed that reproduces his per-map pattern (likelihood 0.998).
The same holds on a hybrid path that takes the controller's grassier first Route 1 crossing (0.997). On a path
with even less forest grass (`grass3000`), two other reachable seeds score 0.25-0.54. They put the Route 1 hit
in the wrong place, though: the south or middle grass block instead of the x = 16 band where he gets it, and
their TM1 values lie 6 000-25 000 cycles from frame 2640's. The two evidence lines meet: 51591 needs TM1 = 2708,
and mGBA reads 2646 at frame 2640. That is 62 CPU cycles apart, while neighbouring frames are 12 000-20 000 apart.
A chance match this close has odds of about 1 in 500. The one modelling gap is that his exact tile path was not
traced.

**Consequence: tier 1 does not reproduce the hardware seed.** On his hardware, the title exit at frame 2640
reads TM1 = 2708. In mGBA it reads 2646, which is 62 cycles fewer. Seed 51591 appears at no title frame from 0 to
43 000 in our emulator (journal 2026-11-27-17-00). The seeds our tables give for frames 2013, 3327 and 11555
are mGBA seeds. Nobody has checked them on hardware. BizHawk runs the same mGBA commit, so tier 2 cannot check
them either.

## 1. Timing: the press is frame 2640

What the stream shows (both 11-07 and 11-10, 60 fps VP9, game window 365,30 1190x795):

- Title fade-in: the first frame after the 4.5 s black gap that follows the intro.
- White fade: the first frame of the white fade that follows the press.

The interval between them, `data/main97-title-press-60fps.tsv` (153 presses, all of `main97-title-press-events.tsv`):

| outcome (frame-check classification) | 13.650 s | 13.667 s | 13.683 s | 13.700 s | 13.717 s |
| --- | --- | --- | --- | --- | --- |
| New Game (he went on) | 0 | 8 | **29** | 0 | 0 |
| reset | 15 | 25 | 9 | 18 | 4 |

The New Game presses all sit at one interval. The resets spread one or two video frames either side. That is
what you would expect if a reset is an early or late press by one or two GBA frames.

The emulator side, from `cargo run --example encounter_seed -- boot <rom> <sym> <n> <press>` (a new subcommand
that prints the mean screen colour per frame):

- Title fade-in: frame 1917 (power-on, no input).
- An A pressed on frame d starts the white fade on frame d + 94. The cry plays, then a 90-frame wait, then
  `BeginNormalPaletteFade(..., RGB_WHITE)` (`decompiled/src/title_screen.c:708-727`).
- So the interval is N = d - 1823 frames.

The video clock is matched to the GBA clock as follows. Between the intro's fade-out and the title's fade-in,
the emulator counts 270 frames and the video shows 4.517 s (270 x 1/59.7275 = 4.521 s). From the copyright
screen to the title fade-in, the emulator counts 939 frames (15.721 s) and the video shows 15.717 s. So the
video seconds x 59.7275 equals GBA frames to within 0.03 %.

With 60 Hz sampling of a 59.7275 Hz source, an interval of N frames reads as one of two neighbouring video
values:

- N = 817 (13.679 s) reads as 13.683 s three times in four, and as 13.667 s otherwise. Observed: 29 and 8.
- N = 818 would read as 13.700 s 72 % of the time. That value was never seen for a New Game press.

So N = 817 and **d = 2640**. The resets at 13.650 and 13.700-13.717 are frames 2639 and 2641-2642.

**Boot.** His capture shows the GBA BIOS logo twice after a reset (a full one, then a short one). After that,
every game segment matches the emulator to within a frame. The 38 s "reset to title" in `main97-frame-check.md`
is our 32.1 s plus that extra BIOS pass and the black before it. It does not affect the seed. TM1 starts at
the title's init (`title_screen.c:351`, `main.c:259-262`) and is read at the title exit (`title_screen.c:735`,
`main.c:264-269`). Only the time from title init to the press counts, and the game sets that time.

The earlier estimate of "about frame 2800" (`main97-frame-check.md` section 4) measured the press as the white
fade. The white fade comes 94 frames after the A, and the 1 s sampling added the rest of the difference.

## 2. Encounters: the seed is 51591

**Species and level do not identify the seed.** The slot roll and the level roll use the global `Random()`
(`decompiled/src/wild_encounter.c:73,172`), and that value depends on the exact frame the step lands on. The
private LCG decides only *whether* a step that passes the gates gets an encounter
(`wild_encounter.c:302-307,661-671`). So the evidence is the **number and position** of the encounters on each
map.

Six continuing hit runs. The contact sheets have one cell every 2 s, run from lab exit to Sammy, and are
not committed. Four runs were read by Haiku subagents and checked against their own timestamps. 2:32:59 was read
by me, and so was the 1:09:02 run's first crossing. The "+s" column is seconds after the start of the crossing.

| stream, press (video) | 60 fps interval | R1 crossing 1 (N) | crossing 2 (S) | crossing 3 (N) | Route 2 | forest -> Sammy | Sammy starts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 11-07 1:09:02 | 13.683 | 0 | 0 | RATTATA Lv3 at 1:14:42, +14 s | 0 | 0 | 1:17:12 |
| 11-07 2:11:09 | 13.683 | 0 (start not covered) | 0 | PIDGEY Lv3 at 2:16:46, +14 s | 0 | 0 | 2:19:20 |
| 11-07 2:32:59 | 13.683 | 0 | 0 | PIDGEY Lv3 at 2:39:02, +14 s | 0 | 0 | 2:41:24 |
| 11-07 3:06:30 | 13.683 | 0 | 0 | RATTATA Lv3 at 3:12:39, +14 s | 0 | 0 | 3:15:05 |
| 11-10 5:30:29 | 13.683 | 0 (start not covered) | 0 | RATTATA Lv2 at 5:36:20, +15-18 s | 0 | 0 | 5:38:46 |
| 11-10 6:00:41 | 13.667 | 0 (start not covered) | 0 | RATTATA Lv3 at 6:06:28, +14 s | 0 | 0 | 6:09:00 |

- **Position.** In two runs I took the full-resolution frame just before the battle wipe (2:39:00 and 3:12:37).
  It shows the player on the path at (15-16, 18). A three-tree row (x 10-15, rows 15-16) is above-left, the
  grass band x 16-21 rows 13-17 is above-right, and the row-20 ledge with its x 9-10 gap is below
  (`frlg map Route1`). Two seconds later the battle starts, so the encounter falls on his first few steps into
  that band.
- **The pattern repeats.** Same crossing, same second, while the species changes (Pidgey or Rattata, Lv2-3).
  This is what one fixed private-LCG seed plus per-frame global `Random()` produces.
- **What he said.** "bro this is the same seed ... as last run" (11-07 srt 2:44:35-2:44:59) comes right after
  the 2:32:59 run. The run before it, 2:11:09, had the identical Pidgey at +14 s.
- His whole forest takes about 37-48 s with zero encounters. On the controller's 72-check forest line, no seed
  at all allows that (`seed_match.py`), so his forest line is a low-grass one, like `walk_grass_cost` 400.

**Matching.** `human-run/tools/seed_match.py` cuts a path into segments at each map load (each Route 1
crossing, Route 2, the forest). It then computes the exact P(hits per segment = observed) for every u16 seed,
using the per-step model in `encounter_seed_scan.py` with the gates as coin flips. Pattern: Route 1 crossing 1
= 0, crossing 2 = 0, crossing 3 = 1, forest to Sammy = 0.

- On the grass-avoiding path (`path-grass400-s7.json`: Route 1 21/5/21 encounter-tile checks, forest 43):
  51591 scores **0.998**, 64965 scores 0.077, and three seeds score 0.0004. Every other seed scores 0.
- On a hybrid path (the controller's first Route 1 crossing, 22 checks, then grass400): 51591 scores **0.997**,
  64965 scores 0.011, and every other seed scores 0.
- On `path-grass3000-s7.json` (forest 40 checks): 51591 scores 0.90, 64965 0.57, 899 0.54, 63372 0.41, 12712
  0.25, 16365 0.11. 64965 and 63372 cannot be reached from any TM1 value. 899 and 12712 hit first on rate test
  17, and that test falls on the middle or south grass block (Monte Carlo: (12, 25-27) or (8-9, 32)), not on
  the x = 16 band. Their TM1 values are 8656 / 23641 and 12948 / 27933, all 6 000 or more cycles from mGBA's
  2646. 16365 (TM1 49238 / 64223) mostly gives 3 encounters.
- On the controller's current path (`path-current-v5b-s41.json`, forest 72 checks): no seed can give 0 in the
  forest. His walk has far fewer forest grass tests than our controller's.
- 51591's private LCG (`(x >> 16) % 1600`) gives 24 misses in a row at Route 1 rate (336 + buff), then 76 on
  test 25. Tests 26-28 miss. Test 29 (311) would hit only on Route 1, and the forest stays below its threshold
  until Sammy. On the grass400 path, test 25 falls on the third Route 1 crossing at x = 16, y 6-17 (Monte
  Carlo over the gates). On the hybrid path it falls at (16, 14-15) about half the time. That is where he
  meets it.
- Which TM1 values give these seeds? The title exit seeds `gRngValue` from TM1 (`main.c:264-269`). The first
  `Random()` goes to the save-block offset (`load_save.c:75`, `SetSaveBlocksPointers`) and the second seeds
  the wild LCG (`new_game.c:103`). So seed = `LCG1(LCG1(tm1)) >> 16`.
  - 51591 comes only from **tm1 = 2708**.
  - 64965 cannot be reached from any TM1 value.
  - Frame 2640 reads tm1 = 2646 in mGBA. The nearest frames, 2639 and 2641, read 55935 and 22275.
- Of the six seeds with P(at most 1 encounter) ≥ 0.5 on the grass400 path, three cannot be reached from any
  TM1 value (16895, 16603, 15850). Two can be: 51591 (tm1 2708) and 29839 (tm1 31820 / 46805). **He targets
  the best seed that the title press can reach.**

## 3. Against frames 2013, 3327 and 11555

Encounters New Game -> Sammy:

| title frame | mGBA seed | grass400: mean, P(≤1) | current: mean | if hardware TM1 = mGBA + 62 (a guess): seed, grass400 mean |
| --- | --- | --- | --- | --- |
| **2640 (Main97)** | 42534 | 6.05, 0 | 9.35 | **51591, 1.00** (the observed seed) |
| 2013 | 5475 | 2.01, 0 | 6.1 | 14532, 4.70 |
| 3327 | 63401 | 2.00, 0 | 7.2 | 6922, 4.01 |
| 11555 | 31467 | 1.58, 0.416 | 4.9 | 40524, 5.05 |

The last two columns rest on an **assumption**: that the 62-cycle offset is the same at every frame. With
only one calibration point, this is a guess. The read position within a frame moves by thousands of cycles
from one frame to the next (neighbouring frames differ by 12 000-20 000 in TM1, not by a constant 18 752 =
280 896 mod 65 536). So the offset may well differ at other frames. What is solid: **the three journal frames
are verified only in mGBA, and Main97's frame is verified on hardware** through the encounters he gets. For a
human-run plan, the defensible choice is his frame and his seed:

- Press A at frame 2640: 44.20 s from power-on, or 13.68 s (817 frames) from the first frame of the title
  fade-in, which a human can see.
- The plan then gets 1 encounter to Sammy on the grass-avoiding walk, almost surely.

In the simulator and controller, apply this by writing the wild seed 51591 (as `encounter_seed poke` does).
Do not reproduce it through a frame-2640 press, because mGBA gives 42534 there.

## Caveats

- One calibration point (frame 2640 <-> TM1 2708). The +62-cycle offset is measured once.
- The encounter evidence uses our grass400 path as a stand-in for his walk. His exact tiles were not traced.
  A path with more forest grass would rule 51591 out (current path: 3 encounters). The match is still sharp,
  because no other reachable seed fits.
- The New Game / reset labels come from `main97-frame-check.md` (1 s sampling). The 60 fps interval is
  measured independently of them.
- Not scanned: 11-03, 11-06, 11-09, 11-11, 11-14, 11-12. A later change of target, for example after an offset
  change, would show as a different New Game interval.

## Files

- `data/main97-title-press-60fps.tsv`: every press, with the fade-in and white-fade video times and the
  interval.
- `human-run/tools/seed_match.py`: the segment likelihood.
- `crates/frlg-human/examples/encounter_seed.rs boot`: the emulator timeline.
