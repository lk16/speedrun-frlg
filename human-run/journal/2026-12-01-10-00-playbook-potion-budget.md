# 2026-12-01 playbook p8: Sammy / Brock fidelity, the Potion budget

Branch `worktree-agent-a6bbaf2c3df574a39` (human-run merged first, and again for the renderer rework at 65ddd9fb).
Scope: power-on to Misty. The human was away; assumptions at the end. Tables: `human-run/playbook/DESIGN.md` phase 12.

## 1. Sammy, Liam and Brock fidelity

Method of phase 6 at scale: the played `tutorial` states (32 p6/p7 runs) and `pewter-gym` states (52: p6, p7, and the
`pbhunt-b7` / `t7` arms) resumed with seeds 2000-2023 (2016 emulator fights), each replayed 400 times by `pbfid`, plus
the 90 unique played fights themselves. Four simulator bugs, all in `battle.rs`:

1. **Bind was a status move.** `EFFECT_TRAP` is a 15-power hit plus `MOVE_EFFECT_WRAP`
   (`data/battle_scripts_1.s:829-836`); the engine dealt no damage. The wrap also ticked once too often (the counter is
   decremented before the tick, `battle_util.c:872-889`), Bind was vetoed while the target was wrapped (that check,
   `AI_CBM_CantEscape`, is Mean Look's), and wraps did not end when the user left (`battle_main.c:2375,2450`).
2. **Defense Curl had Defense Up's viability script.** `EFFECT_DEFENSE_CURL` is not in `AI_CheckViability`
   (`battle_ai_scripts.s:660` lists `EFFECT_DEFENSE_UP` only), so Brock's Geodude ties it with Tackle: the emulator lost
   HP on 547 of 1110 turn-1 menus, the simulator's Geodude Tackled a third of the time.
3. **No end-of-turn effects on the winning turn.** The last foe's faint sets `B_OUTCOME_WON` before
   `BattleTurnPassed`, which then skips `DoBattlerEndTurnEffects` (`battle_main.c:2953-2963,4433-4439`): no poison
   tick after Sammy's Weedle faints. The simulator ticked: HP after a won Sammy fight 1.4 HP low.
4. The AI's tie-break list is now built as the game builds it (a new best at slot >= 1 enters twice).

Also fixed: the simulator gave the forest's hidden Potion before Sammy; the controller takes it after him (calib v10).

| | emulator deaths | simulator expected, before | after |
| --- | --- | --- | --- |
| Sammy, 768 resumes | 21 | 30.1 | 25.0 |
| Liam, 1248 | 9 | 12.2 | 12.2 |
| Brock, 1239 | 69 | 50.3 (Bind fixed; less before) | 61.3 |

All inside now. The played power-on deaths (Sammy 2 and Brock 1 in 32 p6/p7 attempts) are not a fidelity gap: per
state the emulator dies as often as the simulator; the old simulator was lenient on Brock only at low HP.

The coordinator's find (same session): a field rule that matched but could not act (Liam's "poisoned: walk to 99 HP",
the off switch) ended the rule list, hiding the Antidote and Potion behind it. Field rules now fall through such a
rule (`Engine::field_action`, the simplifier follows). No played or simulated p4-p7 attempt reached Liam or Brock
poisoned (the forest-exit cure), so no number moves.

## 2. The Potion budget

Money from the decomp: ¥4808 at the Pewter mart (3000 + prizes; prize = 4 x level x class value,
`battle_script_commands.c:5373`), +360 on Route 3, ¥500 for the Route 4 Magikarp. p7's list leaves ¥58-208, so the
Magikarp was skipped in 11 of 14 played p7 attempts. Options, each timed on paired played resumes (same seed):

- TM39 sale (Brock's TM, price 3000, sold at half, `item_menu.c:1933`): +7.3 s, and the Magikarp is paid (+6.3 s
  expected). Potions to 13: sim (b) 2 410 -> 2 383.
- No Awakenings: 2 more Potions for -2.5 s, but they are owed after Misty (not priced): 2 375. Not adopted.
- Item balls: forest (21, 34) +8.7 s, the only Potion before Brock (2 407 alone, 2 379 with the sale); forest (49, 60)
  +13.1 s and Mt. Moon 1F (26, 32) +11.9 s: no gain. Repels: all 4 are used by B2F. Balls: none are bought.
- `pbsim --opt` then raised the Potion thresholds (Sammy 0.4, Brock 0.5, Misty 0.6): `p8-misty`.

New controller params (`play/early.rs`, `early2.rs`): `tm39_sell`, `pewter_potions`, `pewter_awakenings`,
`forest_potion_ball`, `forest_potion_ball2`, `mtmoon_potion`; calib v10 gives / times them.

## 3. Re-measure

| | p7 | p8 |
| --- | --- | --- |
| sim (b) s per Misty, n 10 000 seed 21, corrected binary | 2 410 | **2 383** |
| sim (a) EHT at WR+20m | **192.2 h** | 219.1 h |
| sim deaths | 6.3 % | 3.0 % |
| played, beat Misty (seeds 81-96) | 14 of 16 | **16 of 16** (`pbpot-p8-s81..96`) |
| played Misty battle end, median | **28:37** (+36 s on the WR) | 29:48 (+107 s) |
| paired (14 seeds) | | +92 s median, +63 mean |

`tools/gap.py`: p8 loses on Misty (+22 s, 8 menus at the 60 % Potion), Route 3 (+9), Mt. Moon (+10), the forest
ball (+9) and the mart (+7). `play-verify` passes on `pbpot-p8-s83` and `s91`. The two objectives disagree: (b) wants
the Potions, (a) and the played clock do not. DESIGN Open 000000 names the next candidate (TM39 + 12 Potions with p7's
thresholds).

## Assumptions made

- `p8-misty` is committed because it is the measured one; whether it replaces p7 depends on which objective decides,
  (a) or (b). That is the human's call; NEXT.md says so.
- Emulator resumes ran with frozen binary copies in the scratchpad; the battle-engine changes do not touch the
  playbook controller (it decides through the engine and reads the battle from RAM), so resumes started before a
  rebuild are unaffected.
- Duplicate played samples (a resume that replayed its source exactly, e.g. `pbhunt-b7-s92` = `pbhunt-p7-s92` at
  Brock) are counted once.

- The Route 4 Magikarp (human review item 19) is part of the route: when the Pewter mart leaves money for it, it is
  bought. p7's mart left 418 or less in 11 of 14 played attempts, so p7's played times are about 6 s flattered.
