# 2026-11-29 04:00 — ext-L1: League round 1 from the power-on states (fin-b-s116, fin-c-s117..121)

Branch `worktree-agent-a9d7d07319a92076c`. Tier 1 only, no `--pb-rollback`, at most 3 plays at once. Runs
`runs/human-play/ext-L1-{a..i,i2}-*`. Rules: `playbook/tools/league_rules.py` (league1), `sections/victory.json`
(`shops` at `route22`), `legs2::route22` (the flight). ext-M (money / dex) merged before rounds c..i.

## Why the power-on state was weaker (indigo-mart, `frlg-human play-inspect`)

| state | Blastoise | HP | Def | bag at the League door | ¥ left |
| --- | --- | --- | --- | --- | --- |
| fin-b-s116 | Lv 51 | 148 | **105** | X Special 14, X Acc 3, X Speed 3, Full Restore 5, Hyper 6, **Max Potion 0** | 2014 |
| fin-c-s117 | Lv 51 | 158 | 117 | same, Max Potion 1 | 1326 |
| ext-C2-f5-s83..90 | Lv 51-52 | 150-162 | 113-132 | same, Max Potion 1-2 | 470-2470 |

Same level, moves and PP. The s116 carry has the lowest HP and the lowest Def (IVs; the starter differs), so every
physical hit is bigger; and the bag is the same small one in every state: 11-13 heals. **But the ext-C2-f5 states
fail too**: with the merged rules (batch a, from indigo-mart) they reached the Hall of Fame in 2 of 8 (Champion 5,
Lance 2 deaths), and s117 in 0 of 1. E's 6 of 8 was measured on the ext-A-smoke2 states, whose bags came from the
old controller. Every death in a and in fin-d-s116 / -s1161 is the carry with no HP heal left in the bag
("no heal item in the bag" at Lance or the Champion), except one crit Body Slam on Lapras at 71/150 (fin-d-s1162).

Where the heals went (per fight, mean over the runs that reached it; `ext-L1-heals.py`): Lorelei 2.6 (Lapras: Body
Slam ~37 a turn, Sitrus Berry and Lorelei's Full Restores), Bruno 3.9, Agatha 1.5, Lance 3.2, Champion 2.0 (batch a).
Two heal-hit loops: **Machamp** (Cross Chop 79-82 a hit on 154 HP: a Hyper Potion to full leaves it under the 65 %
line after the next hit, so it heals every turn until Cross Chop misses; 4-6 Hyper Potions) and **Lance's Gyarados**
(Dragon Rage, a fixed 40, against a 55 % line: a heal every second turn during the three setup turns).

## What changed (final = batch i)

- **Purchases after Giovanni 3** (`victory.json` shops at `route22`, new flight in `legs2::route22`: Viridian ->
  Celadon -> Saffron -> Viridian, ~6 800 frames, ~113 s): Celadon 5F Guard Spec 1, X Defend 4 (700 / 550,
  `decompiled/src/data/items.json`, `CeladonCity_DepartmentStore_5F/scripts.inc`); Saffron Hyper Potions to 18 with
  the rest of Giovanni 3's prize (1200; Indigo sells none, `IndigoPlateau_PokemonCenter_1F/scripts.inc:53-61`).
  Indigo list: one Full Restore, then Max Potions (was Full Restores to 5). Not in Main97's bag (X Defend, more
  potions): a base-case choice for a carry with Def 105.
- **Lorelei**: Lapras heal line 40 % (a max non-crit Body Slam is ~48 on Def 105, guess from the gen-3 formula) and
  paralysis cured there; one X Defend on Lapras.
- **Bruno**: X Defend to +2 first on the lead Onix (every Bruno hit is physical), X Special +2 and X Speed there (it
  has Roar, `sParty_EliteFourBruno`), one more X Special on Hitmonchan's first turn (+3: Surf one-hits the fighters;
  stage ratios `decompiled/src/pokemon.c:1442`); heal lines 50 % on Onix / the Hitmons; Machamp: Surf whenever its bar
  is <= 60 % (the carry is faster, base 78 vs 55, `species_info.h`), heal at 50 %. Bruno's order was Onix 51,
  Hitmonchan, Hitmonlee, Machamp, Onix 54 in all 8 runs of d (a +4 on the second Onix, tried in c, came too late).
- **Lance**: one X Defend on Gyarados (kept for the Hyper Beams), its heal line 40 %; Dragonite heal line 80 % (base
  Speed 80 > 78, it moves first; its Hyper Beam one-hit a 99/159 carry in e-s1163).
- **Champion**: Guard Spec first against Pidgeot's Sand Attack (two Surfs missed at -2 in g-s1165; Main97 opens with
  it), one X Accuracy (keep 1) instead of two.

## Results (Hall of Fame / runs; deaths by fight)

| batch | rules | start | HoF | deaths |
| --- | --- | --- | --- | --- |
| fin-d (coordinator) | merged human-run | s116 indigo-mart | 0/3 | Lorelei 1, Lance 1, Champion 1 |
| a | merged human-run | C2-f5 x8 + s117, indigo-mart | 2/9 | Lance 2, Champion 5 |
| b | Saffron Hyper to 14, Indigo FR 2 | s116 giovanni x8 (+ s117, C2-s83..85; 3 stopped) | 0/8 (1/12) | s116: Bruno 4, Agatha 1, Lance 1, Champion 2 |
| c | + Machamp / Onix 54 rules | s116 giovanni x8 (+ s117, C2-s83; 3 stopped) | 1/8 (2/10) | Bruno 6, Lance 1, Champion 1 |
| d | Bruno 50 % lines, Lapras paralysis | c's indigo-mart x8 | 1/8 | Bruno 3, Lance 1, Champion 3 |
| e | + X Special +3 on Hitmonchan | c's indigo-mart x8 | 3/8 | Bruno 2, Lance 2, Champion 1 |
| f | Hyper to 18, FR 1, Dragonite 80 % | s116 giovanni x8 | 0/8 | Bruno 3, Agatha 1, Lance 2, Champion 2 |
| g | + X Defend 4 (Celadon) | s116 giovanni x8 | 2/8 | Lorelei 2, Champion 4 (Bruno 0 of 6) |
| h | + Guard Spec, X Defend on Lapras | s116 giovanni x8 | 2/8 | Lorelei 2, Bruno 1, Champion 3 |
| **i** | Gyarados 40 %, no X Defend at the Champion | s116 giovanni x8 | **4/8** | Bruno 1, Agatha 1 (fin-c), Lance 1, Champion 3 (1 fin-c) |
| **i** | same | fin-c-s117, s119, s120, s121 giovanni | **2/4** | (in the line above) |
| **i2** | same | ext-C2-f5-s83..90 giovanni | **5/8** | rival 7 1, Bruno 1, Agatha 1 |

Final rules: **11 of 20** to the Hall of Fame (s116 4/8 with 8 seeds; fin-c 2/4; C2-f5 5/8), against 2 of 12 with
the merged rules (a + fin-d). **The target (7 of 8) is not met.** 8 seeds per variant do not separate small changes
(f and e differ by three small rules and went 0/8 and 3/8).

## Open

- Heals still run out: in every i death at the Champion the carry entered with no HP heal left (15-16 heals for five
  fights; heals per fight in i: Lorelei 2.9, Bruno 2.3, Agatha 2.3, Lance 4.1, Champion 3.3). More money before
  Indigo (the dex's Great Balls, ext-M) or fewer setup turns under fire are the levers left.
- Lorelei's Lapras is a long fight (Bite only: Water Absorb, Ice resisted; Sitrus Berry + Full Restores); a crit Body
  Slam kills below ~96 HP.
- The route22 flight costs ~113 s; the Celadon stop could move to the first Celadon visit (B/C sections) and the
  Saffron one to the post-Sabrina stop if the money is there then.
- In-battle Revive (2 in the bag, unused in round 1) is not supported by `pb_turn` (E journal).
