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

## 4. Save file and options: do they explain the 62 cycles? (2026-11-27, journal `2026-11-27-22-00-sound-seed.md`)

**Short answer: no setting reproduces TM1 = 2708.** Stereo sound is the largest factor. It closes about
two thirds of the gap: TM1 2680-2690 against the target 2708. The best combination still falls 18 cycles
short. The video also shows that **his cart holds a valid save**, and that shifts our absolute press frame
from 2640 to 2648 or 2649 (same N = 817 after the fade-in).

**Method (tier 1, real BIOS boot as in `encounter_seed boot`).** We wrote a real flash image in the
game's own format, so `LoadGameSave` reads it at boot (`decompiled/src/intro.c:1000-1010`). The image is
built by `encounter_seed mksave`:

- sectors 0-13 hold SaveBlock2, SaveBlock1 and PokemonStorage, cut into 3968-byte chunks
  (`decompiled/include/save.h:8-30,63-71`, `decompiled/src/save.c:43-72`);
- each sector has a `CalculateChecksum` footer (`save.c:614-628`) and signature 0x08012025;
- the counter is even, because the slot read is `gSaveCounter % 2` (`save.c:444`).

`mgba-sys` gained `frlg_core_load_save_mem` (an in-memory `VFileMemChunk` passed to `core->loadSave`).
`encounter_seed cfg` reports what the boot loaded, then presses on each frame. For every save:
`gSaveFileStatus` = 1 (OK) and the options read back as written. Two kinds of block content were tested:

- **default**: a no-save boot's blocks after `Sav2_ClearSetDefault`;
- **late**: blocks from a Hall-of-Fame-era LeafGreen state (`1122-lgdescent-s11-v4-final/0573484-two-island.state`).

They give **identical** TM1 values. Block content does not matter. Only the options and the slot count do.

**(1) The sound option is applied before the title.** These values were read on the first frame the
title accepts input (`Task_TitleScreenMain` scene 3 / state 1):

| save | `REG_SOUNDCNT_H` (0x04000082) | `SoundInfo.mode` (`*0x03007FF0` + 9, `gba/m4a_internal.h:185-201`) |
| --- | --- | --- |
| none, or Mono (`optionsSound` 0) | 0x3302 | 0x01 |
| Stereo (`optionsSound` 1) | 0x210E | 0x00 |

These are the two branches of `SetPokemonCryStereo` (`m4a.c:1758-1775`), which
`CB2_InitCopyrightScreenAfterBootup` calls right after `LoadGameSave` (`intro.c:1003-1009`). The mode bit
is what `CgbModVol` tests on every CGB-channel volume update (`m4a.c:903-923`). Mono skips `CgbPan`, and
Stereo runs it. So the VBlank mixer's CPU time depends on the option.

**(2) A valid save delays the boot by 8-9 frames, and his video shows that delay.** `LoadGameSave` runs
before the copyright screen lights. We measured the gap from the BIOS logo's last bright frame
(luma ≥ 20) to the copyright's first lit frame:

| case | gap (frames) |
| --- | --- |
| emulator, no save | 175 |
| emulator, 1-slot save | 183 |
| emulator, 2-slot save | 184 |
| Main97 11-07 video, 5 boots (0:22:48 - 0:33:14, 60 fps, game crop) | 183, 184, 183, 184, 183 |

**So his cart has a valid save.** The copyright-to-title stretch is the same with and without a save,
which is why section 1's anchors (all taken after the copyright) did not see this. His title A, 817
frames after the fade-in, is title-ready + 640: frame 2640 with no save, **2648** with a 1-slot save, and
**2649** with a 2-slot save. This is the same moment on the title, so N and the timing in section 1 still
hold.

**(3) TM1 at title-ready + 640** (his press). A = one A tap. Start = one Start tap. "L" is an L tap,
which acts as A only in L=A mode (`main.c:327-333`). In Help mode L opens the help system, and in LR mode
it does nothing on the title, so neither exits.

| save | sound | button mode | A | Start | L |
| --- | --- | --- | --- | --- | --- |
| none (d 2640) | Mono (default) | Help (default) | 2646 | 2654 | no exit |
| 1 slot (d 2648) | Mono | Help | 2648 | 2640 | no exit |
| 1 slot | Mono | LR | 2644 | 2636 | no exit |
| 1 slot | Mono | L=A | 2648 | 2640 | 2640 |
| 1 slot | Stereo | Help | 2680 | 2672 | no exit |
| 1 slot | Stereo | LR | **2690** | 2682 | no exit |
| 1 slot | Stereo | L=A | 2682 | 2674 | 2674 |
| 2 slots (d 2649) | Mono | Help | 2659 | 2651 | |
| 2 slots | Mono | LR | 2640 | 2648 | |
| 2 slots | Mono | L=A | 2641 | 2633 | |
| 2 slots | Stereo | Help | 2675 | 2683 | |
| 2 slots | Stereo | LR | 2681 | 2673 | |
| 2 slots | Stereo | L=A | 2675 | 2683 | |

The hardware target is 2708 (seed 51591). No row reaches it. The closest are 2690 (seed 6680) and 2683
(seed 51110). The neighbouring press frames sit 12 000-20 000 cycles away, as before (raw rows are in the
journal).

Size of each factor, in CPU cycles:

| factor | shift | why |
| --- | --- | --- |
| Stereo vs Mono | **+32 to +46** (+16 to +43 with 2 slots) | `CgbPan` runs in the VBlank mixer, `m4a.c:907` |
| LR vs Help | -4 to +10 (1 slot), -19 to +6 (2 slots) | `RunHelpSystemCallback` returns at once outside Help, `help_system_util.c:46-49`; it runs every frame before the callbacks, `main.c:240-250` |
| L=A vs Help | 0 (1 slot), -18 to +0 (2 slots) | `ReadKeys` remap, `main.c:327-333` |
| Start vs A | ±8 (sign depends on the configuration) | measured; same `JOY_NEW(A_BUTTON \| START_BUTTON)` branch, `title_screen.c:647` |
| a save vs none, title-relative | +2 (1 slot) / +13 (2 slots) with Mono Help A | the boot is 8-9 frames later, which moves the per-frame phase |

The factors do not add. Each one shifts where inside a frame the TM1 start (`title_screen.c:351`) and the
TM1 read (`title_screen.c:735`) execute. That position also depends on the boot's absolute frame
alignment: the 1-slot and 2-slot saves reorder the same settings differently. This alignment dependence is
measured. Its cause is not identified (the m4a frame counters are a guess).

**What remains for the last 18 or more cycles** (none tested here):

- **mGBA timing accuracy.** Possible sources are:
  - ROM prefetch-buffer modelling (`WAITCNT` is set by the game; mGBA approximates the prefetcher);
  - flash, EWRAM and ROM wait states;
  - IRQ entry latency, where the BIOS IRQ handler plus `IntrMain` runs at least twice per frame (VBlank, and VCount 150,
    enabled at boot, `main.c:147,277-282`);
  - DMA-sound FIFO DMA cycle stealing.

  An 18-40 cycle error over the two partial frames is plausible for any of these. This is a guess: the
  sandbox has no hardware to measure against.
- **Game Boy Player or GBA SP/Micro differences.** The CPU and bus timing are the same in design, but a
  Game Boy Player boots its own disc first. Not distinguishable here (external claim, unverified).
- **A wrong seed or frame.** Section 2's match is sharp (0.998), but it rests on our grass400 path. The
  frame comes from 60 fps timing (N = 817, two-value reading). A press at N = 816 or 818 is 12 000+ cycles
  away and cannot be "62 cycles off".
- **Settings not modelled.** Text speed, frame type, battle style and scene are not read between the
  title init and the exit; we found no code path that reads them there. The save's block content was
  tested (default vs late) and has no effect.

External claim (public RNG guides, not checked against anything mounted): the FRLG title seed depends on
Mono/Stereo, button mode, and A vs Start. Tier 1 agrees that all three move TM1: Stereo by tens of
cycles, the others by single to low double digits.

**For the plan:** nothing changes. Keep poking seed 51591 in the simulator (section 3). Tier 1 cannot
reach 2708 at his frame under any cart setting, so the hardware gap stays a tier-1 limitation. If his
settings must be modelled, prefer a save with **Stereo**, since it is the only factor large enough to
matter at this scale. His actual settings are not visible in the videos checked.

## 5. Options carried into a new game (2026-11-27, same journal)

A save holding Fast text, battle scene Off and style Set keeps those options through New Game. The
reasons, in the decomp:

- The title exit resets defaults only when the save is empty or invalid (`title_screen.c:740-741`).
- `NewGameInitData` (`new_game.c:107-150`) clears SaveBlock1 and selected SaveBlock2 fields, but never the
  options and never calls `SetDefaultOptions` (whose only callers are `Sav2_ClearSetDefault`,
  `new_game.c:88-92`, and through it `intro.c:1008`, `title_screen.c:741`, `reset_save_heap.c:23`).
- The Oak speech takes its text delay from `GetTextSpeedSetting()` (`oak_speech.c:761`,
  `new_menu_helpers.c:658-663`).

Tier 1 (`encounter_seed newgame`) uses one fixed input policy for every save:

1. title A 30 frames after the title is ready;
2. on the main menu, DOWN to NEW GAME then A;
3. A on every other frame;
4. player name: one letter, START, A;
5. rival: the first preset.

SaveBlock2 options were read at the player naming screen (mid speech) and on the first bedroom frame with
control:

| save | at naming | in bedroom | New Game -> bedroom control |
| --- | --- | --- | --- |
| none | text Mid, scene on, style Shift | same | 3085 frames |
| Mid / on / Shift | text Mid, scene on, style Shift | same | 3083 |
| Slow / on / Shift | text Slow | text Slow | 3083 |
| **Fast / Off / Set** | **text Fast, scene Off, style Set** | **same** | **2354** |

- **Fast saves 729 frames (12.2 s)** on the timed stretch from New Game (`CB2_NewGameScene`) to bedroom
  control. This is measured with the A-every-other-frame policy, and a slower human mash would likely save
  more.
- Slow equals Mid under this policy (measured, not explained).
- The main-menu DOWN + A happens before `CB2_NewGameScene`, so it is off the timer.
- The bedroom control also comes with all three options already set. The controller's bedroom Options
  detour (`crates/frlg-human/src/play/early.rs` `options()`, START -> OPTION, about lines 350-397) would
  then be unnecessary. Its frame cost was not measured here, and the controller was not changed.
- Whether a save on the cart is allowed is a category-rule question that is not settled here.
