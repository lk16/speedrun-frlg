# 2026-11-28 playbook extend, workstream A phase 0: fragments, fixes, smoke run from Misty

Branch `worktree-agent-a4de4a5ba6b239255` (human-run merged at 0369d631). Plan: `playbook/EXTEND.md`; its
new section "Phase 0 result" has the layout, the fixes and the start-state table. Tier 1 only.

## What was built

- Fragment layout: `playbook/p7-misty.json` (frozen base), `playbook/sections/{top,<id>}.json`, optional
  `<id>.enc.json`; `playbook/tools/assemble.py` builds `playbook.json` (`p7-ext`, 22 sections) and
  `--check`s it. `playbook/tools/logistics.py` extracts the controller's logistics per section from a run.
- Schema: `Section.shops` (a mart override at a stage, applied in `shop::mart_topup`), `Section.logistics`
  (rendered only), `Section.controller_fallback`. Render: "**Mart**" lines, an "On the way" list, the
  fallback line; `lead()` no longer ends a sentence at "Mt.", "S.S.", "Lt.", "Mr.", "Dept.", "Co.", "No."
  (the p7 part of `playbook.md` is byte-identical).
- 14 placeholder sections in Main97's split order (the EXTEND.md table), each with `controller_fallback`,
  decomp-cited notes and, from the smoke run, logistics.
- Tests: `sections_cover_the_route_in_order` (every `until` is a stage, in order, ending at `hall-of-fame-2`;
  section lookup for the new stage names), `sections_past_misty_are_not_simulated` (40 attempts equal to
  p7-misty's), `shops_and_logistics_render`. `pbsim --n 400 --seed 3`: identical output for both files
  (Misty 89.8 %, p50 30:39.9, 2387 s per Misty).

## The three bugs of EXTEND.md section 2

1. Boss without rules: in a `controller_fallback` section an unlisted trainer now gets the old policy for
   the whole fight (`battle.rs` `Ctl::pb_off`), logged "no plan in section X: the old controller decides
   this fight". Seen in all p7-ext smoke runs from the Cerulean rival on. Unruled wild species likewise go
   to the old wild path (needed: with no encounter rule the engine runs from everything, which would have
   stopped the dex).
2. Safari in playbook mode: routed to `dex::safari_battle` (no Fight menu in a Safari battle,
   `decompiled/src/battle_controller_safari.c`).
3. Arena Trap: a run decision on Diglett / Dugtrio becomes a fight (`decompiled/src/battle_main.c:3031,3203`).

## Smoke run

First try (`ext-A-smoke-s83..90`, no rollback): all 8 died between rival-cerulean and lift-key (rivals, field
poison). Playbook mode ends the attempt on a death, so a debug flag `--pb-rollback` now lets the smoke run
roll back as legacy runs do; the deaths stay in the log as data.

With it (`ext-A-smoke2-s83..90`, p7: old policy past Misty; `ext-A-ext-s91,93,94,95`, p7-ext):

| | result |
| --- | --- |
| reach `indigo-mart` | 11 of 12 (s95 died 12 times at celadon-shopping, field poison, before the fix) |
| pass E4 round 1 | 5 (s83, s87, s89, s91, s93); s84-86, 88, 90, 94 stopped at Lance or the Champion, also with 40 retries (`ext-A-smoke3-*`) |
| first Hall of Fame | 3:20-3:27 of game time (Main97 2:48:50) |
| owned at Oak | 40 (s83); 24 dex-fill sites hunted |
| rollbacks in smoke2 | 438: field-poison faint 113, Champion 1 111, Lance 1 100, Nugget sale 36, hideout walk 24, Bruno/Agatha 22, rivals 22, the rest under 3 each |

Controller rot fixed on the way (each a crash or soft-lock):
- Field poison: the playbook rule "lead fainted = whiteout" held past Misty, where the party has 5-6 mons and
  the game whites out only when all have fainted (`decompiled/src/field_poison.c:76-77`). Now only inside the
  p7 sections.
- The Celadon Nugget sale (s87): the A that starts the sale landed while the list moved; 36 soft-locks.
  Replayed from `celadon` with the fix: sold, 0 rollbacks (`ext-A-nugget-s87`).
- Dex finish planner: one Eevee for Jolteon, Vaporeon and Flareon, one Nidorina for the Moon Stone and the
  Route 11 trade ("SPECIES_EEVEE is in no box" in s87, s89, s91, s93; NIDORINA in s83). Bodies are counted
  now. Consequence: s83 at 49 and s87 at 53 had no plan to 60 after their 24 fills; replayed from `oak-scene`
  with the fixed planner (`ext-A-post-s83/87`), the fills hunt on and both reach 60.
- dex-finish-party withdrew the old party's Eevee after it had evolved (s89).

After the fixes, `ext-A-post-s83` and `ext-A-post-s87` went through the Sevii postgame, Mewtwo (Master Ball,
then TM34 / TM26 / TM04), Lorelei 2 and Bruno 2. Both then died 20 times to Agatha 2 (after deep rollbacks to
Lorelei 2): **the furthest checkpoint is `bruno-2`; no run reached `hall-of-fame-2`.** `ext-A-post-s89` died at the
Warehouse admin (16 times, stopped by hand at `dotted-hole`); `ext-A-smoke3-s84` passed Lance on its 2nd deep
rollback and was stopped by hand at the Champion.

Not fixed (left for workstream B): the walk out of the Rocket Hideout bumps at B1F (20, 20) / (21, 20) with "no
path on the live grid, one on the layout's", 70 deaths over the 8 seeds; every seed passed on a later retry.

## Assumptions (the human was away)

- `sell` in `shops` sells the whole stack (what `shop::sell` can do), not `[ITEM, n]` as EXTEND.md proposed.
- The placeholders carry no reset rules and no trainer rules: the old controller decides everything past
  Misty, so B-E start from the legacy behaviour.
- The smoke runs use the p7 file (no section past Misty); its behaviour past Misty is the same as p7-ext's
  placeholders (both hand everything to the old controller), and p7-ext's own runs (s91-95) agree.

## Open problems

- The League with the old policy: Lance 1, Champion 1 and Agatha 2 stop most seeds even with 20-40 retries.
  Playbook mode has no rollback, so workstream E needs rules (X items, Full Restore / Revive thresholds,
  switches) or a stronger carry; the old policy plus this party does not survive.
- The dex: 40 owned at Oak after E4 R1 (Main97: 60 before it). Workstream D.
- The hideout walk-out soft-lock (B), the field-poison guard's items past Misty (Potion only at 6 HP: no
  Super / Hyper Potion; legacy behaviour, left alone).
- The final runs must drop `--pb-rollback`.
