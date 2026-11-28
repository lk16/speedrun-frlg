# 2026-11-29 playbook p4-misty: the gap to Main97, the poison whiteout, the lab battle, Route 3 Potions

Branch `worktree-agent-aa9d1305385837613` (human-run merged in at ec35e678). Scope: power-on to Misty only. The
human was away; assumptions at the end. Tables and citations: `human-run/playbook/DESIGN.md`, "Gap to Main97"
(phase 8).

## 1. Gap table

- WR VOD landmarks to Misty with the METHOD.md pipeline (`battle-feat.sh` 0-1800 s, `nonfight/timeline.py`, frame
  sheets read by eye): `video-analysis/data/wr-landmarks-misty.json`, findings in `wr-3.25.25-main97.md`
  ("Landmarks to Misty"). Two corrections on the way: the run timer is video - 4.8 s (the panel was read at four
  times), not - 35 s; and Main97's splits are pressed at the battle-end fade, so "Misty 28:01" is before the badge
  text and TM03, while our "31:05" was after both.
- `human-run/playbook/tools/gap.py` prints the table from played runs' events.
- Like for like the p3 gap was +144 s at the Misty battle end (30:26 against 28:01), not 202 s. We are 123 s
  ahead at Brock (the WR catches bugs and fights on Route 1) and 256 s behind from Brock to Misty: 20 more action
  menus (Route 3 +10, Mt. Moon +7, Misty +2; no Torrent, two Water Guns a mon, Potions), the required Spearow hunt
  (70 s), the hidden second Rare Candy (43 s) and the Cerulean mart (26 s). The controller's walking, text and
  menus are within a few seconds of Main97's everywhere.

## 2. The "Robin detour"

Reproduced in 15 of 120 Route 3 resumes; `FRLG_WALK_DEBUG=2` showed it was a field-poison whiteout: a carry
poisoned at 13/40 HP after James, one guard check per walk plan, a 77-tile plan to the Route 4 Center, faint
(`field_poison.c:93-118`), wake in the player's house, walk back 600 tiles. Fixed: the guard runs before every step,
and under the playbook a field faint is a death. Re-run: 0 of 120, stage mean 327.7 -> 311.7 s. The simulator's
base already matched the fixed controller (124.1 s against 109.4 + 13.4), so it needed no change.

## 3. The lab battle

The Oak tutorial controller's `HandleInputChooseAction` is a static of the same name as the player's, and the
symbol table kept only the first: the action menu was never seen and the mash chose Tackle. `SymbolTable::all`
plus the Oak address and `OakOldManHandleInputChooseMove` fix it; the lab plays the playbook's rules. New
`Cond::FoeTurnLt` and `lab_tail_whips`: 2 whips, lab losses 7.3 -> 2.5 % in the simulator.

## 4. Controller-execution gaps

None above about 10 s per section once the two bugs above are fixed; the field columns differ by the post-battle
text accounting (our battle end is the outcome, his the fade) and by playbook extras. Nothing cheap left there.

## 5. Playbook-choice gaps

`route3_potion_below` 0.2 and `route3_heal_below` 0.15 (were the shared 0.3): Route 3 fights in Torrent more often.
`pbsim --opt` n 10 000 seed 31: 2599 -> 2527 s per Misty with the lab whips. Bigger levers listed in DESIGN.md
Open 00 (Mt. Moon thresholds and the Center skip, a Torrent Brock, a Route 3 Spearow hunt before the Center).

## 6. Scores

| | before (p3-misty) | after (p4-misty) |
| --- | --- | --- |
| (b) wall s per Misty beaten (sim n 10 000 seed 21) | 2 607 | 2 534 |
| (a) EHT at WR+20m | 248.7 h | 222.5 h |
| sim Misty beaten / p50 section end | 83.2 % / 31:49 | 87.5 % / 31:31 |
| played: beat Misty | 10 of 10 | 11 of 12 (one Misty death) |
| played section end (Water Pulse taught) median (min-max) | 31:05 (28:48-32:10) | 30:39 (28:53-33:13) |
| played Misty battle end, median | 30:26 | 30:02 |

## Assumptions made

- The WR video stands in for the LG PB section by section (only the PB's splits exist; they are within 18 s).
- Gap attribution: a playbook choice is what is done (each extra action menu priced at `calib.turn_s` 10.5 s;
  catches, hunts, heals, pickups, purchases), the controller is how fast the same thing is done. Estimates, marked
  "about" in the table.
- A field-poison faint is a death for the human (a whiteout to Pallet); the playbook resets on it.
- The Route 3 Potion thresholds are Route 3's only; Brock, Mt. Moon and Misty keep the shared ones.
- route3_heal_below 0.25 scored 1 s better than 0.15 (2526 against 2527 s): noise; kept 0.15.
