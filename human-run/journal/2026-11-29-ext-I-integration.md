# ext-I: B + D integration check, misty to snorlax (2026-11-29)

Merged playbook (assembled, `--check` current), release build, `--from misty --until snorlax`, no `--pb-rollback`,
seeds 83..90 resumed from `pbhunt-p7-s<seed>`, runs `ext-I-a-s83..90`, 4 at a time.

- Reached snorlax (0 rollbacks, 0 bumps): s83, s84, s88 (frames 327 368, 327 335, 334 469).
- Died in fights: S.S. Anne rival (Bulbasaur) s85, s86, s87, s89 (last checkpoint bike-voucher); Lt. Surge s90 (surge-cans).
- No stuck walk, soft-lock or controller error in any log; the Tower 6F (12, 16) lock did not occur (3 seeds got through Tower).
- The only hunt reached before snorlax is Route 5 (14 hunts, all finished). D's Route 12/15/17/21/Berry Forest hunts lie
  past snorlax and were not exercised, so nothing was disabled.
- B's own 6/8 became 3/8 on the same seeds: the Route 5 hunt shifts the RNG/party, and the S.S. Anne rival stays the main
  death (4 of 8). Deaths are not optimised here.

## S.S. Anne rival: diagnosis (no fix found)

Entering the fight, ext-I-a and ext-B-f3 are the same on the same seeds: Wartortle Lv 26 on every seed, exp 13 497-14 322 in
both, HP 63-74/74, 8 Super Potions, 3 Awakenings, Mega Kick 5/5 (s87: 4), Potions 0-8 (s85 had 1 and s86 0 in B too; s85's entry
state is identical in both sets, B survived, ext-I died). So D's tables did not change exp, money or the bag here; the fight is
a coin flip on this state. Death pattern: Ivysaur's Sleep Powder, Leech Seed (it re-heals) and Vine Whip (about 30 a turn, one
crit took 46); Mega Kick runs out of PP after 5 uses and Bite does too little to outpace the seed.
Variants replayed from `ext-I-a` bike-voucher on the 8 seeds (deaths at the rival, of 8; entry states are the same each time):
baseline 4 (s85, s86, s87, s89); Awakening 6 + heal at 0.6: 2 of the 4 baseline deaths still die; heal at 0.75: 5; heal at 0.45: 5;
heal 0.45 + Rare Candy eaten before the fight (every seed holds one): 4. None beats the baseline, so none was committed.
Left open: a real answer needs more damage (nothing in the Vermilion mart) or a different lead; a switch to clear the seed is untried.
