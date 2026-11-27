# Main97: title-press frame check, miss cycle, and target frame

All of this is an **external claim** (METHOD.md): what the runner did on video, never why the game behaves that
way. Nothing here is decomp-checked. Videos: `main97-youtube-stream-2026-11-07.mp4` and
`main97-youtube-stream-2026-11-10.mp4` (read-only host mount `ignored/downloaded/`). The Twitch 11-12 VOD
is the same session as 11-10 (identical starter-box readings, `data/starters/`), so it adds nothing. 11-06, 11-14,
11-03, 11-09, 11-11 were **not scanned** (a 11-06 scan was started and stopped).

## Answer in one paragraph

The "about 15 s" is real, but it is the **time he sits on the Continue / New Game menu after the title A press
before committing**, not a reading from a replay or an overlay. 109 resolved title presses in 11-07 and 11-10:

| group | n | menu hold, seconds after the title A: median | IQR | range |
| --- | --- | --- | --- | --- |
| **New Game taken** (continued) | 37 | **17.5** | 16.5-19.5 | 13.5-25.5 |
| **Reset after a slow look** | 25 | 11.5 | 10.5-15.5 | 9.5-29.5 |
| **Reset almost at once** | 47 | **2.5** | 2.5-2.5 | 2.5-8.5 |
| decision >= 9 s (New Game + slow reset) | 62 | **16.5** | 13.5-19.5 | 9.5-29.5 |

So he does **not** have a single check delay. 43 % of the time a miss is called within 2.5 s (the first frame
of the menu); otherwise he holds about 15 s (median 16.5, 62 presses) and then either taps New Game (hit) or
resets (miss). A hit is only visible as "he went on", never earlier than about 13.5 s. Resolution is 1 s
(decoded at 1 frame per second), so every value is +-1 s. 44 further presses were found but could not be
classified (the sampling lost the fade after the menu); they are in the TSV as `unclear` and excluded.

**What he looks at is not established.** Nothing on stream shows a title-press verdict: no overlay field, no chat bot
message at the press, no verbal call in the sampled windows (music or silence). He talks about "the program"
(FlowTimer/Context, ms early/late, hit probability: STRATEGY 1.2) and about the offset. In the one hold I inspected
at 2 s steps (11-10 video 28386-28400, a 14 s hold that ended in a reset) his webcam shows him looking left, then down
at the reset (cell sheet `m97chk-cam5`, scratchpad, not committed). The data fit "reads the timer program's
early/late readout, then decides" better than "watches a replay". **There is no evidence of a replay of his own stream.**
Also: he says "bro this is the same seed as last run" at 11-07 2:44:35-2:44:41, i.e. he recognises the encounter
seed only in play, so the title-time call is a guess from the program, not a verified outcome.

## 1. Frame-check delay, with checkable samples

Definition: `P` = the video second of the last title-screen frame before the press (white flash / menu fade follows),
`R` = first video second of a non-menu frame. delay = `R - P - 0.5`. Hand-read at 2 s steps (contact sheets),
then the automatic scan reproduced them (all within 1 s):

| stream | title A press (video t) | outcome | delay, s | note |
| --- | --- | --- | --- | --- |
| 11-10 | 7:48:51 (28131) | reset | ~6 | first sample, hand read |
| 11-10 | 7:50:17 (28217) | reset | 2.5-3 | |
| 11-10 | 7:51:09 (28269) | reset | 4.5 | |
| 11-10 | 7:52:11 (28331) | reset | 3.5-5 | |
| 11-10 | 7:53:06 (28386) | reset | 13.5-14 | long hold, he talks about the offset ("I really ate times ... changed my offset throughout the fucking day", srt 7:53:14-7:53:25) |
| 11-10 | 7:54:10 (28450) | **New Game** | 15.5 | menu 28452, New Game highlighted 28456, A at ~28465, intro 28466 |
| 11-10 | 7:58:31 (28711) | reset | 2.5-3 | |
| 11-10 | 7:59:25 (28765) | **New Game** | 14.5 | highlighted 28772, A 28777 |
| 11-07 | 3:00:21 (10821) | reset | 3 | |
| 11-07 | 3:01:15 (10875) | reset | 16.5 | srt 3:01:02-3:01:41 offset complaints during the hold |
| 11-07 | 3:02:23 (10943) | reset | 16.5 | srt 3:02:16-3:02:32 "had to change my offsets ... change it back" |
| 11-07 | 3:03:30 (11010) | reset | 3-4 | |

Full list, 153 presses with timestamps: `data/main97-title-press-events.tsv` (columns stream, video t of the press,
menu hold, kind). Method: `ffmpeg -vf fps=1,crop=1190:795:365:30,scale=48:32` over 20-minute chunks,
one process at a time, a colour classifier (title banner / purple-blue menu / black / grey GB logo / Oak blue
panel) and a rule over the sequence title -> menu run -> next state. Classifier checked by hand against the 8
11-10 rows above and the 4 11-07 rows. The classifier and the TSV builder were scratchpad scripts, not committed.

Totals: 11-10 reset 44 (median 3.5), New Game 27 (16.5), unclear 29. 11-07 reset 28 (7.5), New Game 10 (19.0),
unclear 15. Pass rate of resolved presses (New Game / (New Game + reset)) = 37/109 = 34 %, but this is a rate
of "he continued", not of the seed being right; and 11-07 / 11-10 were his bad-offset days (STRATEGY 1.3).

## 2. What he does on a miss

- Soft/hard reset is done by a button on his GBA-in-GameCube-GBI hardware; the picture goes black and the GB logo appears
  within 1-3 s (frame `GAMEBOY` in the sheets). No Swiss/GBI reload is needed normally. Four of 70 cycles
  (for example 11-10 at about 28138) the capture shows "elgato No Signal" then a Swiss menu and the cycle
  costs about 100 s instead of 50.
- **Reset to next title press: median 50.5 s** (n = 70 cycles; IQR 50.5-51.5; range 49.5-135.5; 4 of 70 above 70 s,
  the Swiss reloads). Press to next press after a miss: median 56.5 s (IQR 54-65). The title screen is up
  **38 s after the reset frame** (n = 66, range 37-49) and he presses **13-14 s after the title appears in all 66
  cycles** (13 s in 47, 14 s in 19; sampling is 1 s). It is a fixed target, not "when he feels ready".
- So the full miss cycle is about **53-54 s press-to-press for a fast miss** (2.5 s + 50.5 s) and about **62-67 s
  for a slow miss** (a 12-16 s hold + 50.5 s), plus a rare ~100 s for a Swiss reload. Nothing is pressed during the
  boot (he waits out the Game Freak intro, the title is not skipped).
- After a title hit he still plays on to the lab: the starter test (stats page) is the second reset gate, 190-200 s
  after the title press (11-10 starter stats page at 28646, reset 28652).

## 3. Where he does NOT check

The starter IV box at the bottom right is a **prediction overlay of the starter frame** (starters/2026-11-06.md:
zeros after reset, flickering candidates in the walk, sometimes mismatching the game). It gives nothing at the
title press. The encounter seed is checked in the forest or later; he said "this is the same seed as last run" after
the first encounters (11-07 2:44:35). If the plan needs a verified hit/miss at the title press, the evidence says he
has none beyond his timer program, and a replay-of-stream check was not seen.

## 4. Target frame ("which title press does he aim for?")

**Superseded by `main97-target-frame.md`.** At 60 fps, his press is our frame **2640**, not about 2800. That
estimate counted the white fade as the press, and the fade comes 94 frames after the A. His hardware wild seed
is 51591.

- **FRAME values in the starter IV box**: 509 readings with timestamps over 11 streams, `data/main97-frame-readings.tsv`
  (from `data/starters/*.jsonl`). Range **8110-11807**, median 9065. 35 accepted-final starters: 8138, 8193, 8242, 8501,
  8519, 8551, 8567, 8669, 8700, 8712, 8753, 8760, 8778, 8839, 8855, 8876, 9057, 9268, 9370, 9499, 9599, 9688, 9728,
  9922, 9937, 10268, 10375, 10386, 10558, 10786, 10876, 10883, 10958, 11203, 11807. The box values are **starter
  frames** (inference: 8110 frames = 135.8 s, about 51 s to the title press plus the 1:10-1:30 on the timer to the
  ball). They are not the title press. They vary over 3 700 frames because he picks the best Squirtle from a table.
- **The title press**: fixed at 51 s after the visible reset (50.5 s median) and 13-14 s after the title appears, in 66
  of 66 measured cycles. The frame to frame spread cannot be measured at 1 s sampling; a hit-rate of 34 % for
  "continued" is compatible with +-1 frame noise.
- **In our frames** (our emulator, journal 2026-11-27: title up at 33.5 s = frame 2000): if the hardware title-to-press
  gap equals the emulator's, his target is about 33.5 + 13.5 = **47 s, roughly frame 2800 (2750-2850)**. If instead the
  boot offset (his title appears 38 s after the reset frame, 4.5 s later than our 33.5 s) is the same everywhere, then the
  50.5-51 s from the reset frame is the same moment. Either way it is about **47-51 s from power-on**.
- **Against the candidates**: 2013 (33.70 s) is 0.2 s after the title appears; his press is 13.5 s later. 3327 (55.70 s) is
  22.2 s after the title appears, **about 5-9 s later than his press** (the nearest of the three). 11555 (193.5 s) needs the
  title to be left open for a further 160 s. **None of the three matches**; the nearest is 3327. His target is not
  in the journal's tables, so the journal's "2 encounters" frames cannot be assumed to be his seed.
- **What he says about the target**: nothing in the transcripts names a frame number or seed value
  (STRATEGY 2: "No seed number or threshold is ever spoken"). Good-seed talk: "a perfect two encounter forest"
  (11-09 4:31:05, via STRATEGY 2), "encounter manip saves a minute". Chat column was not read for this
  (Main97Bot messages are not frame numbers in the OCR already done, `data/chat-A.md`, `chat-B.md`).

## Caveats and what a second pass could add

- 1 s sampling: all delays +-1 s; the title-to-press constant (13-14 s) could hide frame-level noise.
- Two days only (both drift-affected, STRATEGY 1.3); a good-offset day (11-06 afternoon) may have a different
  fast/slow mix. Not scanned: 11-06, 11-14, 11-03, 11-09, 11-11.
- I did not identify what he reads during a 15 s hold (program window not on stream). An audio pass for the
  holds (srt has mostly music) or his monitor layout would settle it.
- 44 presses `unclear`; they do not change the medians (their median 15 s is the slow group).
- Mapping his hardware time to our frame count assumes the same BIOS intro length; tier-2 BizHawk was not used.

## Files

`human-run/video-analysis/data/main97-title-press-events.tsv`, `.../data/main97-frame-readings.tsv`.
