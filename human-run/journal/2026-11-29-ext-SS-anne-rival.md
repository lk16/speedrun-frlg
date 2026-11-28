# ext-SS: the S.S. Anne rival (2026-11-29)

Tier 1 only. Fight: `TRAINER_RIVAL_SS_ANNE_BULBASAUR` (Pidgeotto 19, Raticate 16, Kadabra 18, Ivysaur 20,
`decompiled/src/data/trainer_parties.h` `sParty_RivalSsAnneBulbasaur`; AI `CHECK_BAD_MOVE | TRY_TO_FAINT |
CHECK_VIABILITY`, `decompiled/src/data/trainers.h:4272`). Entry state on every seed: Wartortle **Lv 26** (verified in
`pbstart`), 63-74 HP, 8 Super Potions, 3 Awakenings, Mega Kick 5 PP. This Wartortle has SpD IV 0 and a Rash nature
(`pbstart` ivs/nature), so Vine Whip does 21-24 to it.

## What a losing fight looks like

Dead-branch battle text was not kept (the `dump` path wrote only a picture and a state). `session.rs` `dump` now also
writes `dead/<frame>-<tag>.events.jsonl` (events since the last checkpoint). Reproduced ext-I-a s85, s86, s87, s89 from
`bike-voucher` with their own seeds (`ext-SS-repro-*`, all four died again, identically).

- The rules fire (section `rocktunnel`), the lead is the carry, items are used as written (HP jumps by 50 / 20), and
  the death is inside the fight (no later fight involved).
- Ivysaur's AI, as observed: Leech Seed once, then Sleep Powder whenever we are awake and unstatused, Vine Whip when we
  are statused (`AI_CBM_Sleep` / `AI_CBM_LeechSeed`, `decompiled/data/battle_ai_scripts.s:216,414`). Seeded, we lose 9
  a turn and it gains 9 (`decompiled/src/battle_util.c:790`), so Vine Whip + seed is about 30-33 a turn.
- **Root cause: a bad rule.** The Ivysaur rule healed at 60 % and Potioned at 40 %. 60 % of 72 is 43, and one Vine Whip
  + seed from full leaves about 40, so every awake turn was a Super Potion and every asleep turn an Awakening: s87 spent
  turns 5-12 (8 turns) on SP, Awakening, SP, Awakening, ... with zero attacks while the seed refilled the Ivysaur; s85 the
  same over turns 6-13. The Potion (20) heals less than one turn's damage. All 8 Super Potions went before the
  Ivysaur was below half, and the Raticate / Kadabra then finished a low lead (s89).
- No engine bug found. Mega Kick missed 6 of 14 in the four repros (75 % accuracy, `decompiled/src/data/battle_moves.h`
  MOVE_MEGA_KICK; no Sand-Attack or Kinesis in the text), which is bad luck, not a mechanic.

## Fix (Ivysaur rules only, `sections/rocktunnel.json`)

Awakening when asleep above 40 %; Super Potion at <= 40 % (in reach of a Vine Whip + seed); Awakening; Paralyz Heal;
Bite when its bar is <= 40 % (100 % accurate, flinch); Mega Kick while it has PP; Bite. No Potion rule.
Chosen with a rough Monte Carlo of the fight (`scratchpad ext-SS-sim.py`, Gen 3 damage formula, the AI above; a guide,
not evidence): old rules 24 % deaths, this one about 10 %; extra Awakenings and the heal order while asleep barely matter.

## Measured (tier 1, no `--pb-rollback`)

| set | rules | S.S. Anne rival deaths |
| --- | --- | --- |
| ext-I-a (bike-voucher -> hm01 inside a misty run), seeds 83-90 | old | 4/8 |
| `ext-SS-b1000`, bike-voucher -> hm01, seeds +1000 | old | 1/8 (s90) |
| `ext-SS-a0`, bike-voucher -> hm01, same seeds | new | 1/8 (s87) |
| `ext-SS-a1000`, seeds +1000 | new | 1/8 (s83) |
| **`ext-SS-f1-s83..90`, `pbhunt-p7 --from misty --until snorlax`** | new | **1/8 (s87)** |

f1: 6 of 8 reach snorlax; deaths per fight: S.S. Anne rival 1/8 (s87), Lt. Surge 1/8 (s86: the lead fainted to a
Surge-gym trainer and the weak party lost Surge, the lead-faint cascade B already noted). No other fight killed.
Old rules pooled 5/16, new 3/24: the "about half" was partly noise (the old rules on fresh seeds lost 1/8), but the
heal loop is real and gone. s87's entry state is the hard one (Pidgeotto confuses itself, Ivysaur seeds first, three
Mega Kick misses); it still dies.
