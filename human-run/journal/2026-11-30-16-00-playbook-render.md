# 2026-11-30 playbook rendering: a concise `playbook.md`, `playbook-notes.md`, the review video

Branch `worktree-agent-a518de2581149149e` (human-run merged first). The human asked for `playbook.md` to be a
concise, human-readable route (NEXT.md REDESIGN): short bullets, encounter tables by rate with one action per
species, trainers in order with one line per foe mon, reset rules, the target HP, no walking paths. It was
correct but noisy. **Only the rendering changed**: `playbook.json`, the engine and the strategy are as they were
(another agent is changing the strategy and the simulator). Design: `playbook/DESIGN.md` "The renderer".

## 1. What changed

- `playbook/simplify.rs`: a condition simplifier on the domain of observations a run can produce (lead alive,
  HP <= a max-HP bound, level <= highest planned level + 5, an accepted starter, no battle facts in the field).
  It folds the optimiser's switches (`Lv <= 0`, `HP <= 0 %`, `HP >= 110 %`, a walk to 99 HP) and keeps only the
  rules that can be a first match. `agrees_with_the_engine` checks it against `Engine::cond`, `first`,
  `field_action` and `encounter` on random observations, for the committed parameters and for all of them
  x0, x1.1 and x100; a deliberately wrong fold (`HP <= 31 %` as false) fails it.
- `playbook/render.rs`: one compact section per stretch; a heal rule shared by every fight of a section (or every
  foe of a trainer) said once; same-action species grouped; all-run sites in one line; game names ("Water Gun",
  "Poké Ball", "Nidoran♀", "Swimmer Luis", "Route 3"); skipped optional trainers as "Skip Bug Catcher Rick.";
  no Parameters section. The notes, citations and simulator numbers, the rules that are off with their
  parameters, and the parameter table go to the generated `playbook-notes.md`, keyed by section and by the rule
  as `playbook.md` words it. `md_is_current` checks both files.
- Lines: `playbook.md` 297 -> 120 (40 %; the section bodies are about a third, the setup and the reading key take
  the rest). `playbook-notes.md` 169.

## 2. Before and after

Brock, before (14 lines):

```
- **Leader Brock** (Geodude Lv 12, Onix Lv 14); facts at Lv 12
  - before: if poison: walk poisoned down to 11 HP (Torrent entry); if poison: Antidote; if HP <= 9: Potion
  - Geodude Lv 12 [outspeeds; Tackle hits up to 7, crit 14]:
    - if HP <= 40 % and 1+ Potion: Potion (in-battle heal)
    - if in Torrent (HP <= 1/3): Water Gun (OHKO in Torrent)
    - else: Bubble (2 hits; OHKO in Torrent)
  - Onix Lv 14 [slower; Rock Tomb hits up to 12, crit 24]:
    - if HP <= 40 % and 1+ Potion: Potion (in-battle heal)
    - if its first turn and HP <= 0: Withdraw (Rock Tomb range)
    - if in Torrent (HP <= 1/3): Water Gun (OHKO in Torrent)
    - else: Bubble (2 hits)

Reset if timer >= 17:40: Brock too slow.
```

After (4 lines):

```
- **Leader Brock** (you Lv 12). Before: if poisoned: walk down to 11 HP; if HP <= 9: Potion. In battle, first: if HP <= 40 %: Potion.
  - Geodude Lv 12 [faster; Tackle <= 7, crit 14]: if in Torrent: Water Gun (OHKO); else Bubble (2 hits; OHKO in Torrent)
  - Onix Lv 14 [slower; Rock Tomb <= 12, crit 24]: if in Torrent: Water Gun (OHKO); else Bubble (2 hits)
- **Reset** if timer >= 17:40.
```

Route 3, before (43 lines), the encounter table and Colton:

```
- Route3 (rate 21):
  - Spearow 35 %, Lv 6-8: if none owned: catch (if HP <= 10 and 1+ Potion: Potion (in-battle heal (exact HP: the Mt. Moon Center heals after))): Tackle while the bar is above 50 %, then Poke Ball (up to 5) (the Farfetch'd trade (ingame_trades.h:66-80): required before Misty); if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun; else run
  - Pidgey 30 %, Lv 6-7: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun; else run
  - Nidoran F 14 %, Lv 6-7: (the same)
  - Jigglypuff 10 %, Lv 3-7: run
  - Mankey 10 %, Lv 7: (the same as Pidgey)
  - Nidoran M 1 %, Lv 6: (the same as Pidgey)
...
- **Bug Catcher Colton** (Caterpie Lv 10, Weedle Lv 10, Caterpie Lv 10); facts at Lv 13
  - before: if HP <= 15 %: Potion
  - Caterpie Lv 10 [outspeeds; Tackle hits up to 4, crit 8]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); if not in Torrent and HP <= 0 % and HP >= 10: Tackle (4 hits; 3 hits if Atk >= 20, 95 % acc) (stall into Torrent: let it hit (Main97, video-analysis/main97-torrent.md)); else Water Gun (2 hits; OHKO in Torrent if SpA >= 24)
  - Weedle Lv 10 [outspeeds; Poison Sting hits up to 4, crit 9]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits; OHKO in Torrent)
  - Caterpie Lv 10 (as the first)
```

After (24 lines for the whole section), the same part:

```
- In every battle, first: if HP <= 20 %: Potion.
- Wild, Route 3:
  - Spearow 35 % Lv 6-8: if none owned: catch it (if HP <= 10: Potion; Tackle while its bar is above 50 %, then up to 5 Poké Balls); else run
  - run: Pidgey 30 %, Nidoran♀ 14 %, Jigglypuff 10 %, Mankey 10 %, Nidoran♂ 1 %
- **Bug Catcher Colton** (you Lv 13). Before: if HP <= 15 %: Potion.
  - Caterpie Lv 10 [faster; Tackle <= 4, crit 8]: Water Gun (2 hits; OHKO in Torrent if SpA >= 24)
  - Weedle Lv 10 [faster; Poison Sting <= 4, crit 9]: Water Gun (2 hits; OHKO in Torrent)
  - Caterpie Lv 10 [faster; Tackle <= 4, crit 8]: Water Gun (2 hits; OHKO in Torrent if SpA >= 24)
```

## 3. A finding the simplifier surfaced (not changed: strategy)

`Engine::field_action` stops at the first matching rule even when it does nothing. Liam's `pre` is "if poisoned:
walk down to `liam_steer_hp` (99 = off); if poisoned: Antidote; if HP <= 14: Potion": with 99 the walk is a no-op,
so **a carry poisoned at Liam gets neither the Antidote nor the Potion** before Liam. The same at Brock: after the
walk to 11 HP the walk rule still matches, so the Antidote after it never runs (the walk is the intent there).
`playbook.md` now says what the engine does ("if poisoned: nothing (stay poisoned); if HP <= 14: Potion") and the
notes list the Antidote rules as never reached. If "99 = off" was meant to let the Antidote run, the fix is in the
JSON (drop the walk rule) or in `field_action` (fall through on a no-op); either is a strategy change and is left
to the strategy agent.

## 4. The review video

- (a) The controller's decision log now says "turn 3: Water Gun (...)", "...: Potion (lead ...)", "catch with Poké
  Balls" (`render::act_label`); `nums.action` keeps the identifier form for the tools, and
  `playbook::fidelity::played_fights` reads both forms. The overlay rewrites older logs' `Move("MOVE_...")`,
  `Item(...)`, `Ball(...)`, `PoisonWalk(Lit(n))` and bare `MOVE_*` / `ITEM_*` into game names (`overlay::game_text`).
- (b) The starter step (the playbook's TID procedure and the old one share `early::starter`) logs `nums.starter`
  and `nums.off_timer`; the overlay also reads the IVs as an array and, for older logs, the "starter accepted ...:
  squirtle Mild" line.
- (c) `frlg video --plan` takes a playbook JSON: the dex grid is its starter plus the species it catches (Caterpie,
  Weedle, Spearow), replacing the old plan's `dex_planned`; the splits are its sections (the `section <id> done`
  events) against the simulated section medians of `<stem>.sim.json`, written by the new
  `frlg-human pbsim --sections-out` (medians of the attempts that beat Misty; a file for another playbook name is
  ignored).
- Verified on `$FRLG_ARTIFACTS/runs/human-play/pbexp-p6-s90`: `play-verify` passes (17 checkpoints). The run played
  p6, so its playbook came from `git show 15039319:human-run/playbook/playbook.json`, simulated with today's
  simulator at n 4000 (Misty beaten 89.4 %; section p50: lab 3:37, route1 7:24, forest 10:21, pewter 13:39,
  route3 19:00, mtmoon 25:09, route4 26:52, cerulean 30:57). Preview and stills: section 5.

## 5. Preview

`frlg video --overlay ... --plan <p6 playbook.json> --preview-frames 20000` into the scratchpad (61 MiB, 337 s,
216 s to render; nothing written to `$FRLG_ARTIFACTS/videos`). Stills at video 168 s (the lab fight) and 300 s:

- starter box: "SQUIRTLE Mild, IVs HP 24 Atk 19 Def 29 Spe 26 SpA 30 SpD 22, 1 reset(s), 0:04:35 off-timer" (read
  from the old log's "starter accepted" line; it said "not picked yet" before);
- chat: "turn 1: Tail Whip (20/20 HP vs BULBASAUR ...)", "turn 3: Tackle ..." (was `Move("MOVE_TAIL_WHIP")`);
- splits: "lab 0:03:15 / P50 0:03:37 / -0:21" (the playbook section against the p6 sim median; 20000 frames reach
  only the first section);
- dex: "plan playbook p6-misty", SQUIRTLE (lit, 0:01:57), CATERPIE, WEEDLE, SPEAROW, "CAUGHT 1 / 4" (was the old
  plan's species list).

Left as it is: the controller's per-turn battle-text line ("moved first true, crit [false, false], ...") is noisy in
the chat; it is a separate event and was not part of this task.

## Assumptions

- The domain bound `level_max` = highest planned level + 5 (24 for p7) is an assumption about the scope (power-on
  to Misty); it only bounds `Lv <= n` and the max HP (Wartortle Lv 24 with IV 31 and 255 EVs: 84 HP), which is what
  makes "walk down to 99 HP" a no-op.
- `fight_if`, hunts, branches and resets are field decisions (no battle in the observation), as in both executors.
- A note's first sentence stays in `playbook.md` when it is at most 100 characters after removing parentheses and
  does not mention Main97 (evidence); this is free text, so the rule is a heuristic, and the whole note is always in
  the notes file.
