# 2026-11-28 playbook extend, workstream B: bill, rocktunnel, hideout, tower (Misty to Snorlax)

Plan: `playbook/EXTEND.md` (B). Tier 1 only, resumed from `pbhunt-p7-s83..90 --from misty --until snorlax`,
no `--pb-rollback`, a death ends the attempt. Fragments: `playbook/sections/{bill,rocktunnel,hideout,tower}.json`.
Runs: `runs/human-play/ext-B-*` (final set `ext-B-f3-s83..90`). `playbook.json` / `playbook.md` are NOT committed here
(integrator assembles).

## What the fragments contain (base case, not optimised)

- Trainer plans for every trainer the controller fights in those stretches (list from the smoke run
  `ext-A-smoke2-s83`; parties from `decompiled/src/data/trainer_parties.h`, cited in each note). One move per foe
  species: Water Gun on Lv < 17 fodder, Water Pulse otherwise, Bite on Psychic/Ghost/Slowpoke (and on grass for
  ordinary trainers: Mega Kick has 5 PP), Mega Kick on grass and Gyarados in the rival / Giovanni / Surge fights and on
  Martha's Bulbasaur. `tree: true` on the bosses (rival x3, Giovanni 1, Surge). The Marowak ghost is an `encounters`
  rule (fight, Water Pulse).
- Heals: Super Potion at 40 % (50 % in boss fights, 60 % against a grass foe) while the foe is above 30 % HP or we are
  at 25 %; a plain Potion only at 40 % against a healthy foe; Awakening / Parlyz Heal in boss fights. Before a fight
  (`pre`): Super Potion at <= 50 %, Potion up to 60 % (85 % for bosses and grass trainers), only while the lead is alive.
- Shops: Cerulean mart at `rock-tunnel` sells the Nugget (half of $10000, `decompiled/src/data/items.json`) and buys
  Super Potion to 10 and Repel to 5; Vermilion mart at `hm01` Super Potion 8 and Awakening 3 (mart list
  `VermilionCity_Mart/scripts.inc`); Lavender mart at `lavender-heal` Great Ball 15, Antidote 2, Super Potion 8
  (`LavenderTown_Mart/scripts.inc:29-37`). All counts are guesses sized to the money.
- Logistics notes per section; Main97 comparisons are only where `main97-route.md` has them.

## Code (owned files)

- `early2.rs`: `fight_trainer` calls `pbook::pre_fight` (plan fights of every section); pre-fight heals before the
  Cerulean rival (after a Cerulean Center visit if the lead is under `rival_center_below`, default 0.7), the S.S. Anne
  rival; a Cerulean Center visit before Route 25 when the lead is under `route25_center_below` (default 0.6; seeds
  died to Wayne at 3/64 HP with no heal item); Giovanni; `stock_up` runs a playbook `shops` entry even when the
  controller's own list is empty (it may sell first).
- `legs.rs`: pre-fight before Surge and the Tower rival; **B1F walk-out bump fixed**: the barrier (20..21, 19..20) stands
  until GRUNT_12 at (21, 27) is beaten (`RocketHideout_B1F/scripts.inc` `SetBarrier` / `DefeatedGrunt5`), the live grid has
  it closed and the layout's does not, so `hideout_out` now fights GRUNT_12 first (0 bumps in all later runs, 8 seeds);
  the trash-can puzzle limit is 150 cans instead of 60 (s83 hit 60 by five wrong second guesses in a row, each wrong
  guess re-rolls both locks, `VermilionCity_Gym/scripts.inc` `TrySwitchTwo`).

## Result (final set `ext-B-f3`, playbook = assembled fragments of this commit, 8 seeds, no rollbacks)

- 6 of 8 reach `snorlax` with no stuck walk, no controller error and no bump: s83, s84, s85, s86, s87, s89.
- s90 died at the S.S. Anne rival (Ivysaur); s88's lead fainted in the Tower rival fight (Blastoise) and the weaker
  party then died at Rocket grunt 19 on 7F.
- Deaths per fight in the final set: S.S. Anne rival 1/8, Tower rival 1/8 (lead faint, death later), nothing else.
  No fight killed more than 1 of 8 in the final set.

## What the earlier iterations showed (data, same seeds, different rule versions)

- First version (Water Pulse everywhere, heal at 30 %, no pre-fight heals): 6 of the 8 died at the Cerulean rival (the lead
  entered at 24/61 HP, so a Center visit was added). With that fix (`ext-B-r6`, 4/8 reached the end): deaths at the
  S.S. Anne rival, Rock Tunnel (Martha), the Tower rival.
- Heal logic traps found and fixed: Potion loops against a Leech Seeding Bulbasaur at 20 % foe HP (healing 20 HP a turn
  for 20 HP of damage); healing at 65 % against a Raticate (50 HP heal into a 29 HP hit: no turn left to attack);
  `Potion` on a fainted lead (7 Potions wasted, `hp_ge 1` guard added).
- Cascade: when the lead faints in a won fight the controller carries on with the weak party (no Revive, no Center),
  so one faint becomes a death some fights later. Not fixed (needs a Center/Revive decision in the controller).
- Grass is the danger: a Lv 20-22 Ivysaur / Bulbasaur does 30-60 HP a turn to a Lv 26 Wartortle with 70-80 HP
  (Razor Leaf is super effective on Water), and Sleep Powder wastes turns without Awakenings.

## Open

- S.S. Anne rival (Ivysaur) is still the most likely death; Main97 reaches it at Lv 27 (`main97-route.md` section 3) and
  the old controller won it with a one-shot Mega Kick at higher HP. A sensible next step is an Awakening/Super Potion
  count check or a level target before it.
- Lead faint cascade (above).
