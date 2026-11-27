# Main97's trainer ID check and the Squirtle table

Session 2026-11-27 (journal `journal/2026-11-27-23-00-tid-starter.md`). LeafGreen. Videos: Main97's YouTube
streams 11-07 and 11-10 (read-only host mount, `METHOD.md`), plus the committed starter-box readings of all
eleven streams (`data/starters/*.jsonl`, `data/main97-frame-readings.tsv`). What he does on video is an
**external claim**. The mechanisms are cited to `decompiled/`.

## Answer

| question | answer | evidence |
| --- | --- | --- |
| what the visible ID No. is | the TM1 value read at the player naming screen's exit, i.e. the CPU cycles spent in the naming screen mod 65536 | decomp, section 1 |
| how it seeds the starter | `gRngValue` = that same u16 at the naming exit; his overlay FRAME n = the n-th `Random()` after it gives the PID low half | 509 of 510 box readings, section 2 |
| does our starter model hold on hardware | **yes, exactly, offset 0** (FRAME n = PID-low call n). His missed ball presses land on the same TID stream 1-4 indices off | 59 trainer cards, 30 miss readbacks, section 2 |
| naming-screen cycle gap, hardware - mGBA | **about -220 cycles** (hardware reads fewer). 48 of 52 attempts fall within +-75 of -210; the chance level is 8. The title gap is +62, so the two gaps differ in sign and size | section 3 |
| his target rule | Rash or Mild, SpA >= 30, Spe >= 22, HP >= 5, Atk >= 8, Def >= 5; the earliest such FRAME from 8110 | his 270 choices, section 4 |
| dead IDs (no target by FRAME 11807) | 4.6 % of TIDs under that rule (0.3 % for Rash/Mild with only SpA/Spe floors) | exact over all 65536 TIDs, section 4 |

## 1. Mechanism: the ID No. is a timer readout

- The player naming screen starts timer 1 when it opens, for the player template only:
  `DoNamingScreen` -> `StartTimer1()` (`decompiled/src/naming_screen.c:427-428`), which writes
  `REG_TM1CNT_H = 0x80` (`src/main.c:259-262`): timer 1 enabled, prescaler 1, so it counts CPU cycles and
  wraps every 65536 cycles (0.233 frame).
- When the fade-out after OK completes, `MainState_Exit` calls `SeedRngAndSetTrainerId()`
  (`naming_screen.c:716-723`): `val = REG_TM1CNT_L; SeedRng(val); REG_TM1CNT_H = 0; gTrainerId = val`
  (`main.c:264-270`). `SeedRng` sets `gRngValue = val`, a u16 in a u32 (`src/random.c:15-18`).
- The title exit does the same (`title_screen.c:735`), but its `gTrainerId` is overwritten by the naming
  exit before anything uses it: the Oak speech ends in `SetMainCallback2(CB2_NewGame)`
  (`oak_speech.c:1784`), and `CB2_NewGame` -> `NewGameInitData` -> `InitPlayerTrainerId`
  (`overworld.c:1527-1532`, `new_game.c:123`) builds the ID as `(Random() << 16) | GetGeneratedTrainerIdLower()`
  (`new_game.c:54-58`), where `GetGeneratedTrainerIdLower` returns `gTrainerId` (`main.c:272-275`).
- The trainer card shows the low half: `(playerTrainerId[1] << 8) | playerTrainerId[0]`
  (`src/trainer_card.c:820`), printed with 5 digits and leading zeros (`trainer_card.c:1141`).

So **the visible ID No. = TM1 at the naming exit = the seed of `gRngValue`**, and the secret ID (the high
half) is the first `Random()` after it. The title press decides the wild-encounter seed
(`main97-target-frame.md`); the naming screen decides the TID and the starter.

What TM1 counts: from the instruction in the entry frame that starts it to the instruction in the exit
frame that reads it. That is (frames in between) x 280 896 cycles, plus the difference of two intra-frame
positions. Each position is the time from VBlank to that instruction, and most of it is the VBlank handler,
where `m4aSoundMain` mixes the music (`main.c:406`). The mixer's time depends on the song position, so the
TID depends on when, in the naming-screen song, he enters and leaves. The song is `MUS_ROUTE24`, started by
`PlayBGM` when Oak first appears (`oak_speech.c:1116`); the naming screen starts no song of its own.

Tier 1 confirms this structure (`crates/frlg-human/examples/tid_naming.rs`, LeafGreen, 1-slot options save):

- the TM1 value depends on three frames: P (`PlayBGM(MUS_ROUTE24)`), E (naming entry) and X (naming exit);
- changing everything else (mash period 2/3/4 frames in the Oak speech, typing the letter 0/7/10/31
  frames later) moves TM1 by at most 9 cycles;
- moving the main-menu New Game press by 10-50 frames with P, E, X fixed: 0-12 cycles;
- shifting P, E and X together by 1, 2, 10 or 100 frames (all relative to the title A): +48, +118, -315,
  -271 cycles (the song plays from a fixed point, but other sound state does not);
- moving E or X alone by one frame: about 18 752 cycles plus a jitter of thousands. Moving P alone by 50
  frames: -6 531.

## 2. Does the starter model reproduce his Squirtles?

### 2.1 Every box reading sits on its TID's stream at offset FRAME - 1

`human-run/tools/tid_invert.py` inverts the LCG (`random.c:9-13`). For a reading (6 IVs, nature) it finds
every 32-bit state whose next four `Random()` calls give that PID nature and those IV words
(`src/pokemon.c:1778,1836-1852`, nature = PID % 25, `pokemon.c:5020-5023`), then walks back to the u16 seeds
within 20 000 steps.

- **509 of 510** box readings (all eleven streams, every role: final, pre-lab, superseded, transient,
  readback) have exactly one u16 seed at exactly **k = FRAME - 1** steps back. So his overlay's FRAME n means
  "PID low = the n-th `Random()` after the seed". Our model is his model, with no offset.
- The one miss (11-07 3:24:31, read as 8427 Mild 31/27/19/31/25/31) has the card ID 39176. On that stream,
  FRAME 8426 is Mild 31/27/19/**30**/25/31. That is a transcription slip (two digits), not a model failure.
- Random matches are negligible: about 0.002 per reading within +-50 of FRAME.

### 2.2 The seeds are the IDs on his trainer cards

`tidchk-findcard.py` (scratch) finds the trainer card in each attempt's first 75 s by its colours. The card is
on screen for only about 10 video frames (about 0.17 s). The ID was cropped at full resolution and read by eye.

- 11-07 and 11-10: **61 attempts with a card.** In 59, the card equals the seed inverted from that attempt's
  box reading. One is the misread reading above, which matches its card once the slip is corrected. One card
  belongs to an attempt whose box reading was not captured.
- Examples: 11-07 2:34 card 02711 -> box Modest 10883 (accepted); 11-10 1:04 card 55035 -> Mild 8416.

So the program takes the ID he reads off the card as its seed. The TIDs are uniform over 0..65535 (294
distinct attempts over all streams, KS D = 0.065, 5 % critical value 0.079).

### 2.3 Hardware check: his misses land on the same stream

The box reading is the program's prediction. The hardware evidence is his **miss readbacks**. After a missed
ball press, the box shows an off-target Squirtle (Hardy, Lax, Gentle, Quiet, Impish, ...) for a moment. These
are the Squirtles he actually got, which the program located on the stream. 34 such readbacks (11-02 to 11-11,
one per attempt, twitch duplicates excluded) all sit on their attempt's TID stream:

| index offset from the target | -4 | -3 | -2 | -1 | +1 | +2 | +3 | +4 | other |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| readbacks | 6 | 3 | 8 | 1 | 2 | 8 | 1 | 2 | -10, +10, +16/+18 |

A Squirtle drawn at random would match some index within +-20 of the target with odds of about 1e-9 (nature and
30 IV bits). So the
starters he receives **are** on the TID-seeded stream, at the index his ball press lands on. That is the
model's hardware validation: seed = card ID, creation = the index his press reaches. Even offsets outnumber
odd ones 27 to 7. This is observed and not explained: tier 1 measured about one index per frame there
(`docs/tricks/starter-manip.md` 1.4).

Accepted starters: in 92 accepted attempts (all streams), the stats screen came up and he kept the run. The
box kept the target reading, so the hit Squirtle equals the prediction. We did not check this separately from
the summary screens: at level 5, many IV sets give the same stats.

## 3. The naming-screen cycle gap (hardware vs mGBA)

**Method.** For each of 54 attempts on 11-07 and 11-10 with a readable card, video fades give four events in
GBA frames after the title A: the New Game press G, P, E and X. Each is placed from the half-level crossing of
its fade, using offsets taken from the emulator's own fades for the same events (scratch `tidchk-measure.py`;
video seconds x 59.7275 = GBA frames, `main97-target-frame.md` 1). Two independent edges per event, the fall
before it and the rise after it, agree to about 1 frame. He is very regular:

- New Game to naming exit: 26.8 s (IQR 26.7-26.9);
- naming stay X - E: 117 frames (IQR 115-118.5);
- E - P: about 955-970 frames.

`tid_naming run` then reproduces each attempt in mGBA with an options save (Fast text, 1 slot): title A at
ready + 640, his G, and P +-1, E +-2, X +-2 around the measured values (75 runs per attempt). Each run gives a
TM1. The question is whether one constant g = TID_hw - TM1_mGBA fits the attempts.

**Result (Mono/Help save, 52 attempts with complete runs):**

| window around g = -210 | 10 | 20 | 30 | 50 | 75 | 100 |
| --- | --- | --- | --- | --- | --- | --- |
| attempts with a run inside it | 18 | 28 | 34 | 42 | 48 | 51 |
| expected by chance (75 uniform draws) | 1.2 | 2.4 | 3.5 | 5.7 | 8.3 | 10.7 |

- Scanning g over all 65536 values with a +-30 window, the maximum is 37 of 52 attempts, at g = -236 to -203.
- A null test re-seeds each attempt's TID with a random shift, 20 times. Its maximum is 9-11.
- The best-matching runs sit at the video's frames or one frame later (dE, dX in {0, +1} for 28 of 52, and
  within +-1 for about 40). So the fade timing is right, and E and X read about half a frame early.
- The Stereo/LR save gives the same picture: on the first 27 attempts, 18 fall within +-30 of g = -234, against
  a null maximum of 6-8. **The sound mode does not move the naming gap** measurably; at the title it moved TM1
  by 32-46 cycles.

**So: the hardware reads about 220 cycles fewer than mGBA over the naming screen. The value is roughly
constant: the residual sd is about 25-30 cycles, and 48 of 52 attempts lie within +-75.** The residuals are
the best of 75 runs, which biases them towards 0, so the true spread may be somewhat wider. Main97's title
gap had the other sign: +62 at one point (`main97-target-frame.md`). Both gaps are differences between two
intra-frame positions (the TM1 start and the TM1 read), mostly from VBlank-handler and mixer timing. No single
clock or offset explains both, so a third screen's gap cannot be predicted from these two. Likely sources
(guess, untested): prefetch, wait states and IRQ latency, which grow with the mixer's load.

**What it means for the starter table: nothing breaks.** The starter depends only on (TID, FRAME) through the
LCG (`random.c:9-13`, `pokemon.c:1836-1852`), and no timer read is involved. So the table is exact on hardware
(section 2.3). The gap matters only if one wanted to *choose* a TID by timing the naming screen. That is
hopeless for a human anyway: one frame of naming stay moves TID by about 18 752 plus thousands, and the gap's
own spread (about +-30) is already larger than any useful tolerance. The TID is a uniform draw that he reads
off the card. An emulator table of "naming frames -> TID" would need the -220 correction plus a check on
hardware; it is not needed for the playbook.

## 4. His target rule and how often an ID is dead

`human-run/tools/tid_starter.py` lists one TID's targets and gives exact statistics over all 65536 TIDs.

**What he picks.** Over 270 attempts with a target (finals, all streams), the targets lie at FRAME 8110-11807.
The median is 9013 and the mean 9190. Every target has SpA >= 30 and Spe >= 22, and the nature is Rash
(181), Mild (66) or Modest (23). He does not take the first Rash/Mild/Modest SpA-30 Spe-22 frame in his range;
he takes it in only 35 % of attempts. The frames he skips are mostly Mild or Modest, with lower HP, Atk and
Def: mean 14 against 19-20 for his picks. A grid fit over nature sets and HP/Atk/Def floors finds this rule:

> **Rash or Mild, SpA >= 30, Spe >= 22, HP >= 5, Atk >= 8, Def >= 5; take the earliest FRAME >= 8110.**

That rule predicts his exact frame in 146 of 270 attempts (54 %). 211 of his 270 picks meet it; most of the
rest are Modest. The remaining differences fit with reach and NPC parity. 8110 is his fastest arrival, and he
cannot always reach the first target in time. Also, about 7 % of indices are unreachable because of the lab
NPCs (`docs/tricks/starter-manip.md` 1.4); his program models that, and we do not.

**Distributions over all 65536 TIDs**, window FRAME 8110-11807. The offset is FRAME - 8110 of the earliest
target:

| rule | dead IDs | offset median | mean | p90 | p99 |
| --- | --- | --- | --- | --- | --- |
| Rash/Mild/Modest, SpA >= 30, Spe >= 22 | 0.02 % | 295 | 425 | 984 | 1941 |
| Rash/Mild, SpA >= 30, Spe >= 22 | 0.32 % | 440 | 627 | 1453 | 2762 |
| **fitted: Rash/Mild + HP 5, Atk 8, Def 5** | **4.6 %** | **783** | **1028** | **2358** | 3477 |
| fitted + Modest | 0.99 % | 547 | 766 | 1786 | 3160 |
| Rash only + HP 5, Atk 8, Def 5 | 21.4 % | 1208 | 1402 | 2962 | 3611 |

The fitted rule's earliest target (median 8893, mean 9138) reproduces his actual picks (median 9013, mean
9190). His remark "97.71 % for a runnable Squirtle ... two dead IDs in a row" (STRATEGY 1.3, low confidence)
implies a 2.3 % dead rate. That lies between the fitted rule with Modest (0.99 %) and without it (4.6 %), so his program's real rule is close
to these.

**Converting to time.** While he waits facing the ball, the stream advances about 1.07 indices per frame:
one VBlank `Random()` per frame plus the lab NPC draws (`main.c:412`, tier-1 step histogram in
`docs/tricks/starter-manip.md` 1.4). That is about 64 indices per second. Under the fitted rule, the wait
beyond his earliest arrival is a median of 12 s, a mean of 16 s, and a p90 of 37 s. This is on the run timer.

## 5. The procedure (as the playbook should state it)

Video times are median values from 54 attempts on 11-07 and 11-10. They are external claims about his
pacing.

1. **Title:** press A 817 frames (13.68 s) after the title fades in (`main97-target-frame.md`). This fixes the
   wild seed and has no effect on the TID. Hold the menu, then New Game, or reset as in
   `main97-frame-check.md`.
2. **Oak speech and naming:** mash through. Name the player with one letter and the rival with a one-letter
   name or a preset. His time from New Game to the naming exit is 26.8 s (IQR 26.7-26.9). His naming-screen
   stay is 117 frames (IQR 115-118.5). Nothing here needs exact timing: a one-frame change in the naming stay
   moves the TID by about 18 752 plus thousands, so any human gets a fresh uniform TID.
3. **Bedroom, trainer card:** START -> the player's name -> read ID No. -> close. He opens it about 1 s
   after the bedroom appears, 19.3 s after the naming exit. The detour costs about 2-3 s of timer, estimated
   from the fades on one attempt. A pre-set options save makes the bedroom Options trip unnecessary
   (`main97-target-frame.md` 5), so the card check replaces that trip.
4. **Look up the TID:** the program lists the TID's targets. Take the **earliest FRAME >= 8110** meeting
   *Rash or Mild, SpA >= 30, Spe >= 22, HP >= 5, Atk >= 8, Def >= 5*.
5. **Reset rule at the card:** if the TID has no target by FRAME 11807, **reset at once** (dead ID, 4.6 %).
   This costs about 64 s of wall time from the title A. One could also reset on a target later than a
   threshold. That threshold is an optimiser parameter: a target at offset t costs t/64 s of timer, against
   about 64 s + a title retry for a fresh TID.
6. **Ball press:** walk to Oak's lab and face the Squirtle ball. The program's beeps time the A that
   dismisses "This POKEMON is really energetic" (`data/maps/PalletTown_ProfessorOaksLab/scripts.inc:1115-1122`,
   creation follows at once). The program also predicts the lab NPCs' moves; the stream index skips about
   7 % of values, which makes those targets unreachable (`docs/tricks/starter-manip.md` 1.4).
7. **Reset rule at the stats screen:** check the stats. If the nature and IVs are not the target's, reset.
   His misses land 1-4 indices off (section 2.3), which almost never gives a target-quality Squirtle.

**Frequencies, from his streams.** P(stats screen shows the target | a target was chosen) = 92 / 272 = 34 %
over all streams. This varies by day: 11-05 15/15, 11-09 8/9, 11-07 7/20, 11-10 11/42. The misses mix
ball-press errors with "Context" (NPC prediction) failures (STRATEGY 1.3). Dead IDs (4.6 % by the fitted rule)
were too few to see directly: every recorded attempt had a target, and an attempt reset at the card leaves no
box reading.

**For the simulator:** draw the TID uniformly from 0..65535 and look up the earliest target with the fitted
rule (`tid_starter.py`). Add (FRAME - 8110) / 64 s to the timer before the ball. Reset at the card when the
TID is dead. Keep the ball-press hit probability as its own parameter, from 0.35 on bad days to 0.9 or more
on good ones.

## Files

- `human-run/tools/tid_invert.py`: reading -> TID and stream offset.
- `human-run/tools/tid_starter.py`: TID -> targets; dead-ID and wait statistics; rank of his picks.
- `crates/frlg-human/examples/tid_naming.rs`: tier-1 placement of P/E/X and the TM1 sweep.
- Scratch (not committed): card finder, fade-edge measurement, the sweeps, the ID crop sheet.

## Caveats

- The target rule is fitted to his picks, not stated by him. His program's rule is unknown, and the "97.71 %"
  quote is low confidence.
- FRAME 8110 as "earliest reach" is his observed minimum, not a measured route time. Converting it to our
  controller's route needs a tier-1 measurement of the index at the ball for our walk.
- Section 3 rests on video fade timing to about +-1 frame (swept +-2) and on our options save. Mono/Help and
  Stereo/LR agree, but his exact save was not reproduced. The Stereo sweep covered 27 of 54 attempts when it was
  written up.
