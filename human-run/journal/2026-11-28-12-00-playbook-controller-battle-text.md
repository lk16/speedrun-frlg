# 2026-11-28: playbook controller: the Magikarp soft-lock, and the battle text in the Obs

Controller-side work only. The playbook's strategy (`playbook.json`) is unchanged.

## 1. The Magikarp salesman soft-lock (`pbook-p4-s5`)

**Symptom.** `pbook-p4-s5` stopped in the Route 4 Center at (2, 3), beside the salesman (object 2 at (1, 3),
`decompiled/data/maps/Route4_PokemonCenter_1F/map.json`). The error was "a yes/no box not reached in 3000 frames".
The screen showed "MAN: Well, I don't give refunds." with party 2.

**Cause.** The run's own `run.ilog` ends at its last checkpoint (`pewter-mart`), so the dead branch could not be
replayed. Resuming it with the committed code diverged after Pewter, so it was reproduced another way. A new
`play-walk` case runs the whole `mt-moon-pc` stage from the `pewter-mart` state under different human-input seeds
(`then: ["stage:mt-moon-pc"]`). Seed 2 failed the same way. Tracing it showed this sequence:

- Before `talk_to`, the party was 1 and `FLAG_BOUGHT_MAGIKARP` was clear. When the walk reached (2, 3), the
  Magikarp had already been bought.
- The walker's `settle()` ran on that tile while the avatar was not yet "free": the field controls were
  unlocked, but the player could not step yet. `settle()` mashes A whenever the player is not free. An A on
  the field reaches `FieldGetPlayerInput` once the avatar stands still
  (`decompiled/src/field_control_avatar.c:104-117`). It started the salesman's script, and the rest of the
  mash answered YES to the sale (`scripts.inc:33-44`). The naming screen got the default name (`settle`'s
  naming branch).
- `route4_center` had checked the flag before the walk. It then talked to him again, which gives the
  `AlreadyBoughtMagikarp` text with no yes/no box (`scripts.inc:26,121-124`), and it waited 3000 frames for a box.

**Fix (two parts).**

- `prims::settle` and `dex::run_npc` no longer press A on the field while no script holds the controls
  (`prims::field_unheld`: `CB2_Overworld` and `sLockFieldControls` clear, `decompiled/src/script.c:197-205`).
  There is no text to advance there, so they wait a frame instead. This is the root cause, and it applies to
  every NPC a settle can face.
- `early::route4_center` talks to him and then hands the dialogue to `dex::run_npc`, which reacts to what is
  on screen. It answers each yes/no box by whether the Magikarp is owned: YES to the sale; NO to the
  nickname, because `givemon` has already set the caught flag (`ScriptGiveMon`,
  `decompiled/src/script_pokemon_util.c:59-67`). It stops when the player is free, so the "no refunds" text
  also ends it. The fixed sequence (yes/no, YES, yes/no, NO) is gone.

**Decline or avoid?** Neither: the buy stays. The human's review confirmed it (item 19 of
`video-analysis/1122-lgdescent-human-review.md`: "buy it", certainty 100 %). The dialogue is short, and the
strategy belongs to the playbook agent. Skipping him would change strategy, not fix a controller bug.

**Verification.**

- New regression case `pbook-p4s5-route3-center` in `human-run/walk-regress.json`. Seed 2 failed before the fix
  and passes after it. Seeds 1-12 all pass: the Magikarp is bought and the party healed.
- The whole walk set: 87 of 87 pass, both with the change and on the old binary.
- Replay of the failing seed through the Center with the current playbook: `frlg-human play --playbook
  human-run/playbook/playbook.json --seed 5 --resume runs/human-play/pbook-p4-s5 --out
  runs/human-play/pbctl-p4s5-fix --until misty`. The Magikarp is bought at frame 65 329, the party healed,
  Route 3 ends at 18:13, Mt. Moon at 23:35, and Misty is beaten. The run then stops on the playbook's own
  reset rule ("Misty too slow", 40:22), which is a strategy matter.

## 2. The last turn's battle text in the Obs

A human reads four things in the battle text: who moved first, "A critical hit!", "<mon>'s attack
missed!", and "It's super effective!" / "It's not very effective…". Until now, tier 1 left them false.

**Tier 1** (`play/battle_turn.rs`, sampled on every frame `battle::Ctl::advance` mashes):

- A frame counts when `gBattleMainFunc` is `RunTurnActionsFunctions` (`battle_main.c:3704-3724`). It must also
  be inside a move action: `gActionsByTurnOrder[gCurrentTurnActionNumber] == B_ACTION_USE_MOVE`, the script
  running as `B_ACTION_EXEC_SCRIPT` (`include/battle.h:34,44`), and the attacker equal to
  `gBattlerByTurnOrder[n]`. Its side is the attacker's bit 0 (`BIT_SIDE`).
- The move counts from its "used" line on: `HITMARKER_ATTACKSTRING_PRINTED`, set by `Cmd_attackstring`
  (`battle_script_commands.c:1108-1120`). A mon that sleeps, flinches or is fully paralysed does not "move".
  The order in which the two sides reach that line is "who moved first".
- The flags follow what the game prints:
  - crit: `gCritMultiplier == 2` without a no-effect result (`Cmd_critmessage`, `:1870-1881`);
  - miss: `MOVE_RESULT_MISSED` but not "doesn't affect" (`Cmd_resultmessage`, `:1937`);
  - super / not very effective: exactly one of the two bits (`:1945-1952`).
- `HandleAction_UseMove` and `HandleAction_ActionFinished` reset the flags (`battle_main.c:3963-3980,
  4453-4466`), so each move's flags stay inside its own action.
- The message box itself (`gDisplayedStringBattle`, decoded with `charmap.txt`) is written as `battle-text`
  events (`EventLog::push_quiet`, kept off stderr). Each turn also gets a `turn-facts` event with the RAM
  reading.
- `frlg-human play-text-check <run dir>` rebuilds every turn's facts from its text lines
  (`battle_turn::facts_from_text`) and compares them with the RAM.

**Simulator**:

- `battle::TurnFacts` is recorded in `do_move`. The move starts after the cancelers. A miss is recorded on
  every accuracy failure, including OHKO moves.
- Crits and the effectiveness line are recorded only for formula moves. The fixed-damage scripts have no
  `critcalc` and clear both effectiveness bits (`data/battle_scripts_1.s:814,824,1197,1721`).
- The facts reach the policy as `PolicyView::last_turn`, and `simx::battle_obs` turns them into `TurnObs`.
- No extra RNG draws, so `pbsim` results are unchanged.

**Playbook**:

- `TurnObs` gains `super_effective`, `not_very_effective`, `foe_super_effective` and
  `foe_not_very_effective`. `Cond` gains the same four.
- `playbook.md` phrases these conditions the way a human would say them:
  - "we moved first last turn" (negated: "it moved first last turn");
  - "after our crit", "after its crit";
  - "after our move missed", "after its move missed";
  - "after "super effective" on our move", and the same for "not very effective" and for its move.

**Verification.**

- The seed-5 replay above produced 94 turns with crits on both sides, three foe misses, five super-effective
  and 22 not-very-effective lines, and 31 turns where we moved first. Every turn's RAM facts equal its text:
  `play-text-check` reports "94 turns checked, 0 disagree".
- Those events are a committed fixture (`play/testdata/battle-text-p4s5.jsonl`) for the test
  `battle_turn::tests::played_turns_match_their_battle_text`.
- More tests:
  - `battle::tests::policy_sees_last_turns_battle_text`: the simulator reports Water Gun on Geodude as super
    effective and Tackle as not very effective, the faster Squirtle moves first, and both sides crit and
    miss;
  - `engine::tests::battle_text_conditions`;
  - `render::tests::battle_text_conditions_in_human_terms`;
  - `battle_turn::tests::{decodes_battle_strings, text_facts}`.

**Small difference left.** The simulator gives a `last` turn only while the same foe mon is on the field
(`foe_turns > 0`). Tier 1 gives one from the second menu of the battle on, so it also has one right after a
send-out. No current rule uses these conditions. The playbook agent can choose either rule when it starts
using them.
