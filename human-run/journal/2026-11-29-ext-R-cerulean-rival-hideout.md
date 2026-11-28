# ext-R: the Cerulean rival and Hideout Grunt 12 (2026-11-29)

Tier 1 only, no `--pb-rollback`. Method as ext-SS: read the `dead/*.events.jsonl` of every failed fight, find the
rule or state that loses it, fix it in the section fragments, measure on resumed seeds. Runs:
`runs/human-play/ext-R-*`; scripts `ext-R-*.py` in the session scratchpad (`ext-R-sim*.py`: rough Monte Carlo of the
Bulbasaur, a guide only).

## Grunt 12 (`hideout`, `hideout-grunts` in `hideout-out`): the carry was already dead

fin-a-s103 and fin-b-s114 entered `TRAINER_TEAM_ROCKET_GRUNT_12` with the Wartortle at **0 HP**: it fainted to
Giovanni's Kangaskhan, and Grunt 12 is met on the walk out (B1F), before any Center. Farfetch'd and Eevee then lost.
fin-b-s113 lost the carry the same way and survived Grunt 12 by luck. Two causes at Giovanni:

- **Paralysis carried in**: Grunt 17's Arbok uses Glare just before Giovanni (s103 frame 266507, s113 272115); the bag
  had no Paralyz Heal, so the Giovanni rule `paralysis -> Paralyz Heal` fell through, and full paralysis cost turns.
- **Bad heal rule**: the Kangaskhan rule healed at 50 % only "while the foe is healthy" (bar > 0.3) or at 25 %.
  Kangaskhan is faster and Mega Punch does ~35 (more after Tail Whip), so at 29/89 HP with its bar at 0.1 (s114) we
  attacked and it hit first.
- After the carry fainted, the engine fallback looped: Disable took Eevee's Quick Attack, the strongest-move fallback
  picked Growl (power 0), and "repeat the last move" then played Growl for 20 turns after the Disable ended.

Fixes: Celadon Dept. Store 2F shop at `xbuy` (2 Paralyz Heal, 1 Revive, `CeladonCity_DepartmentStore_2F/scripts.inc:31,33`;
`early2.rs` `xbuy` calls `mart_topup` there only when the playbook has the entry); Giovanni `pre`: Paralyz Heal when
paralysed; Kangaskhan: Super Potion at 50 % whatever its bar (a first version also healed at 70 % after Tail Whip:
fin-a-s107 then healed six turns in a row while Mega Punch took each Super Potion back, so it was removed); Grunt 12
`pre`: Revive a fainted carry; `engine.rs` `resolve` repeats only a damaging last move (`pbsim --n 400 --seed 3` output
unchanged byte for byte).

Measured (`ext-R-h1-*`, `--from celadon --until hideout-out`, 10 fin runs + 6 ext-A-smoke2 runs): **Grunt 12 0/16,
Giovanni 0/16**, the carry alive after Giovanni in 16/16; Paralyz Heal used before Giovanni twice.

## Cerulean rival (`bill`): Mega Kick misses, Sand-Attack, Sleep Powder and Leech Seed

Entry: Wartortle Lv21, 57-65 HP, Potions only (Pewter), 1-3 Awakenings. Party Pidgeotto 17, Abra 16, Rattata 15,
Bulbasaur 18 [Sleep Powder, Poison Powder, Vine Whip, Leech Seed] (`main97-route.md` section 3, decomp parties); the
Bulbasaur always comes second (the AI picks the best match against Water). Measured damage (exact `foe_hp`): Mega Kick
29-39 (75 % accurate, 56 % after Pidgeotto's Sand-Attack), Bite ~15, Vine Whip up to ~30, a crit ~50; Leech Seed heals
it 7 a turn.

Every death (fin-a-s105, fin-b-s112, fin-c-s118, fin-c-s122 and later ours) is the same story: Mega Kick spammed
against the Bulbasaur misses 2-4 times (mostly after Sand-Attack) while Sleep Powder / Leech Seed / Poison Powder take
turns; the old rule also kept Mega Kicking a Bulbasaur at 1-2 bars, and its Potion heals (20) less than one Vine Whip.
Main97's run here also ended at 2/60 HP (A1), so this fight is risky for him too.

Fix (Bulbasaur rules): Super Potion at <= 30 HP (unless the bar is red and our accuracy is untouched); Awakening; Bite
at a bar <= 0.3 (100 % accurate, KOs <= 14 HP); Mega Kick; Bite. No Potion rule. Shop at `rival-cerulean`: Cerulean
mart (next to the Center), Super Potion to 3 and Awakening to 3 (about $2 350 of the ~$3 300 after Misty; `early2.rs`
`rival_cerulean` calls `mart_topup` only with the playbook entry).

| rules | runs | rival deaths |
| --- | --- | --- |
| old (fin-a/b/c, power-on) | 20 | 4 (20 %) |
| v1: Bite at <= 0.5, SP at 40 %, SP 2 (`ext-R-r1..r3`) | 38 | 6 (16 %) |
| v2: Bite at <= 0.3, SP 3 (`ext-R-r4`, `ext-R-f1`) | 22 | 3 (14 %) |
| **v3 (committed): + SP at 30 HP, no red-bar Bite after Sand-Attack** (`ext-R-r6`, `r7`, fresh seeds +5000/+6000) | 24 | **2 (8 %)** |
| v3 on f1's three dead seeds (`ext-R-r5`) | 3 | 1 |

Target (1 in 16) **not reached** for the rival: the two v3 deaths are Sand-Attack + Leech Seed + Sleep Powder tempo
(r6 s90) and a crit Vine Whip on a sleeping lead at 45 HP (r6 s91). The sim puts the floor of any move policy at about
15-20 % with Sand-Attack in half the fights (pessimistic AI); switching to Spearow to clear Sand-Attack did not help in
the sim. Further levers are outside `bill`: a level or two before Cerulean (p7 sections), or X Accuracy (none on sale).

## Other deaths seen

`ext-R-f1` (misty -> snorlax, seeds +3000, v2 rules): 3 rival, **2 S.S. Anne rival** (s86, s87: the Ivysaur's Sleep
Powder after the Awakenings ran out, long fights asleep; ext-SS's fight), 3 reached snorlax with no other death.
