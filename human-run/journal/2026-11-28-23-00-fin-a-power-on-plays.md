# fin-a: p7-ext played from power-on, seeds 101..108 (2026-11-28)

`play --playbook human-run/playbook/playbook.json --seed S --power-on --until hall-of-fame-2`, no `--pb-rollback`,
runs `fin-a-s101..108`. No crash, stuck walk or soft-lock; no code change.

| seed | last checkpoint | end |
| --- | --- | --- |
| 101 | silph-out | died, Sabrina (TRAINER_LEADER_SABRINA) |
| 102 | tutorial | died in the Forest, Bug Catcher Sammy |
| 103 | giovanni1 | died, Rocket Grunt 12 (hideout-grunts) |
| 104 | lavender-heal | died, rival at the Tower (Bulbasaur) |
| 105 | misty | died, rival Cerulean (Bulbasaur) |
| 106 | bike-voucher | died, rival S.S. Anne (Bulbasaur) |
| 107 | dex-fill-06 | controller error: "dex fill: 40 caught, no balls and no money for them" (league1 done) |
| 108 | cerulean | died, Misty |

Game time at section end (s101): lab 3:27, forest 9:56, pewter 13:54, cerulean 31:45, bill 44:10,
rocktunnel 1:06:53, hideout 1:20:20, tower 1:34:59, koga 1:53:34, blaine 2:18:23, sevii1 2:28:47.
s107: bill 41:28, rocktunnel 1:03:40, hideout 1:17:36, tower 1:32:49, koga 1:51:22, blaine 2:14:41,
sevii1 2:29:18, silph 2:41:51, giovanni3 2:54:59, victory 3:06:08, league1 3:25:45 (Hall of Fame 1),
then the post-HoF dex fill (Oak found 40 caught, 60 needed) ran out of balls and money at dex-fill-07.
Placeholder sections (`controller_fallback`) carry the late game: the dex is still not 60 before E4 (workstream D).

## Resume question
`--resume <dir> --from <stage>` gives one continuous run: `Session::resume` (session.rs:269-304) keeps the
source `run.ilog` frames up to the checkpoint as `prefix` and truncates events to it; `write_outputs`
(session.rs:708-720) writes prefix + new frames to the new `run.ilog` and a fresh `save.sav`
(boot_recorder, session.rs:258, attaches the same options save). The wild-seed poke is a `nums.poke` event
(early.rs:769) inside the kept events, and `ReplaySetup::load` falls back to those when `pokes.json` is
absent (replay.rs:43-49), so `play-verify` and `frlg video` replay it. Gaps: the source `pokes.json` is
not copied (only matters for a backfilled run whose events lack pokes: run `play-setup` on the new dir),
and `playbook.json` is not written into the run dir (copy it for `--plan`).
