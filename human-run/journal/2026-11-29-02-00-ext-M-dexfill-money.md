# ext-M: post-HoF dex fill money (2026-11-29)

Problem: `fin-a-s107` won League round 1 (3:25:45) with 28 caught at the Hall of Fame (40 when it stopped), then
`dex-fill-07` died fatal: "dex fill: 40 caught, no balls and no money for them". Tier 1 only; no `--pb-rollback`.

## Where the money goes (fin-a-s107, events.jsonl)

- Indigo mart: ¥1 114 left after 5 Full Restores + 1 Max Potion (E's `league1.json` list).
- Round-1 prizes: `4 * lastMonLevel * moneyMultiplier * gTrainerMoneyTable[class].value`
  (`decompiled/src/battle_script_commands.c:5373`); Elite Four and Champion are both value 25
  (`decompiled/src/battle_main.c:451-458`), last mons Lv 54 / 56 / 58 / 60 / 63
  (`decompiled/src/data/trainer_parties.h:5483,5521,5559,5597,6249`): 100 x 291 = **¥29 100**, which is
  exactly the ¥30 214 the oak-scene state holds. `moneyMultiplier` is 2 only with an Amulet Coin
  (`battle_util.c:2536`); the bag has none.
- The fill then spent **¥30 000 on 50 Great Balls** (600 each, `decompiled/src/data/items.json`) at
  Celadon 2F for 12 species: 20 of them on two Onix (catch rate 45, 9-20 % a ball) and missed. No valuables
  are left after Indigo (the controller sells them there); TM26 / TM34 are Mewtwo's moves.

## Fix (branch `worktree-agent-a2ebd3a131cf4d46d`)

- `legs3::fill_round` buys **Poké Balls at the Vermilion Mart** (first row,
  `decompiled/data/maps/VermilionCity_Mart/scripts.inc`; Celadon 2F sells none,
  `CeladonCity_DepartmentStore_2F/scripts.inc`), heals at the Vermilion Center on the same trip, refills
  below 10 balls up to 3 a missing species (12..30). A Poké Ball is x1 odds for 200, a Great Ball x1.5 for
  600 (`Cmd_handleballthrow`, `battle_script_commands.c:9549-9556`): half the yen a catch for ~1.5x throws.
  Measured on m2-s107: 83 throws for 22 catches (3.8 a catch, ~¥760).
- Last resort only when not even 10 Poké Balls are affordable: sell TM04 / TM38 there (round 2 sells them anyway).
- `enc_gen.py`: a Poké Ball rule throws 1.5x the Great Ball cap (2->3, 3->5, 4->6, 5->8); all `*.enc.json` regenerated.
- 32 fill rounds (was 24): m2-s89 ran out of rounds at 54 caught (the greedy was down to 5-11 % sites).

## Measured (v2 = merged with E2; m4 = v2 + 4 Escape Ropes, see below)

| run (seed) | round 1 | caught HoF | ¥ HoF | ¥ / caught at national-dex | ¥ Four Island (celio-rainbow) | ¥ league2-entry (arrive -> after shop) |
| --- | --- | --- | --- | --- | --- | --- |
| m2 fin-a-s107 (107) | from hall-of-fame | 28 | 30 214 | 450 / 60 | 2 754 | died Warehouse admin 2 |
| m2 + m4 ext-C2-f5-s87 (87) | won | 35 | 30 725 | 8 981 / 60 | 11 285 | ~17 400 -> 1 337, 62 caught |
| m2 ext-C2-f5-s89 (89) | won | 33 | 31 572 | fatal at 54 (24 rounds out) | - | - |
| m3 + m4 ext-A-smoke2-s89 (89) | from hall-of-fame | 41 | 30 858 | 11 058 / 60 | 13 362 | ~18 600 -> 164, 61 caught |
| m3 ext-A-ext-s93 (93) | from hall-of-fame | 36 | 37 411 | 16 707 / 60 | 19 011 | died wild battle, Cerulean Cave |
| m3 ext-A-smoke2-s87 (87) | from hall-of-fame | 36 | 39 875 | 27 331 / 60 | 29 635 | Escape Rope fatal |
| m3 ext-A-ext-s91 (91) | from hall-of-fame | 41 | 40 328 | 25 788 / 60 | 28 092 | Escape Rope fatal |
| m3 ext-A-smoke2-s83 (83) | from hall-of-fame | 40 | 32 320 | 17 120 / 60 | 19 424 | "Mewtwo not in the party after the battle" (6 in party, 63 caught) |
| baseline ext-D-post-s87 (Great Balls) | - | 36 | 39 875 | 10 975 / 60 | 13 279 | 1 813 after shop |

(Indigo arrival = the mewtwo-state money + the ¥4 450 Pearl / Big Pearl sale.) Same start state, Great vs
Poké: ext-A-smoke2-s87 ¥10 975 -> ¥27 331 at national-dex. Round-1 League deaths of the C2 seeds (resumed from
indigo-mart, merged E2 rules): s83, s84, s86, s88 Champion; s85 (f5d), s90 Lance. Only s87 and s89 won.

## Open (for others)

- **E2**: `postgame.json`'s icefall list tops Escape Ropes up to **3**, the controller uses **4**
  (`legs3::ROPES`: Icefall pocket, Back room, Dotted Hole, Cerulean Cave): "ITEM_ESCAPE_ROPE is not in the bag"
  after Mewtwo in 4 of 6 runs that caught it. m4 used a scratch playbook with 4 (not committed).
- Starting at 28-33 caught the fill still eats almost all of the ¥29 100 (s107: ¥450 left; dex-finish stones
  are ¥2 100 each). Round 2's money depends on how many are caught before the League (workstream D): every
  species caught before the HoF is ~¥800 and ~1 min saved after it. The fill is also slow: 230-360 k frames
  (64-100 min) from 28-33 caught.

## Follow-up: ropes, Cerulean Cave, round-2 money (batch m5, commit 5efd45a0)

- Four Island list (`league_rules.py` -> `postgame.json`): Escape Ropes to **5** (the controller's 4 + a spare).
- **"Mewtwo not in the party" (m3 s83)**: the `mewtwo` section had catch rules for every Cerulean Cave species. With the
  fill's leftover Poké Balls in the bag it caught a Ditto (Lv67, the lead fainted throwing at Lv58-67 foes), the party
  reached 6, and the Master-Ball Mewtwo went to the PC. (`dex::pass_plan` has a guard for this, but the playbook rules
  come before it.) `enc_cfg.py` `sec("mewtwo", ..., catch=False)`: only Mewtwo is caught, everything else is run from.
- Resumed `--from celio-rainbow --until league2-entry` on the 7 Four Island states, no `--pb-rollback`. 6 of 7 reach
  league2-entry. Columns: ¥ arriving at Four Island (celio-rainbow), ¥ for round 2 (mewtwo state + the ¥4 450 Pearl /
  Big Pearl sale; E2's Celadon X items and the Indigo list come out of it), ¥ after the league2-entry shop.

| seed (state) | Four Island | round 2 pot | after shop |
| --- | --- | --- | --- |
| 87 (m2 ext-C2-f5-s87) | 11 285 | 16 887 | 787 |
| 89 (m3 ext-A-smoke2-s89) | 13 362 | - | died at Warehouse admin 2 (¥5 478 after Four Island) |
| 93 (m3 ext-A-ext-s93) | 19 011 | 24 849 | 2 549 |
| 87 (m3 ext-A-smoke2-s87) | 29 635 | 33 519 | 8 719 |
| 91 (m3 ext-A-ext-s91) | 28 092 | 30 090 | 2 290 |
| 83 (m3 ext-A-smoke2-s83) | (state before) | 21 422 | 1 122 |
| 107 (m2 fin-a-s107) | 2 754 | 15 856 | 2 456 |
