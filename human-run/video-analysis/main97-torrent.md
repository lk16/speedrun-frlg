# Main97's Torrent and HP management, Sammy to Misty (2026-11-29)

**External evidence.** This file says what Main97 did on video; it does not say why the game behaves
that way. The mechanism is cited from the decomp where a rule relies on it: Torrent is x1.5 Water power
while `hp <= maxHP / 3` (integer division, `decompiled/src/pokemon.c:2500-2501`); a Potion restores 20 HP
(`decompiled/src/data/pokemon/item_effects.h`, `sItemEffect_Potion`); poison in battle takes `maxHP / 8`
a turn (`decompiled/src/battle_util.c:805-813`), in the field 1 HP every 4 steps
(`decompiled/src/field_poison.c:93-118`).

## Sources and method

| run | video | version | run time | sampled |
| --- | --- | --- | --- | --- |
| **WR** 3:25:25 | `frlgr2-wr-3.25.25-main97.mp4` | FireRed | video - 4.8 s (`data/wr-landmarks-misty.json`) | every trainer and wild battle from Liam to Misty (`data/wr-battle-chains.jsonl` windows, -1 / +2 s) at 1 s; Sammy to Liam at 4.5-5 s |
| **S18417** (the 2026-11-12 stream's deep run, Brock 14:05, Misty 27:07) | `main97-twitch-stream-2026-11-12.mp4` | LeafGreen | video - 8450.3 s (timer 12:09.7 at video 9180) | video 9120-10095 (Liam to the Misty battle end) at 1.5 s, every cell |

METHOD.md pipeline: `tools/frame-sheet.sh` sheets of the game window (3 x 4 cells, 400 px), transcribed cell by
cell by four Haiku agents (HP box, levels, foe box, text box), condensed to change events; 12 cells were checked by
eye against the transcription (all HP readings agreed). The sheets and JSONL stay in the scratchpad (`pbtor-*`).

Not extracted: the other streams' runs past Brock (2026-11-12 attempt 18415, Brock 12:34, and the YouTube streams
of 2026-11-02 / -03); the WR's walk between fights at more than one frame per 4.5 s (field Potions would show
only as an HP jump, and there are none); runner speech (no transcript was searched for this).

## Per fight

T = the Torrent threshold `maxHP / 3`; "in T" = HP <= T at the first action menu. Menus = action menus answered.

### WR (FireRed)

| fight | video (run) | Lv | HP at the first menu | T | in T | what was used | menus | HP after |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Sammy | 638 (10:33) | 7 | 13/24 | 8 | no | Weedle's Poison Sting first: 13 -> 10 and **poisoned**; Bubble; a Potion at 7/24 (to 24/24); Bubble x2 | 6 | 17/26 Lv 8, **poisoned** |
| (walk) | 700-753 | 8 | 17/26 PSN | | | **walked poisoned** through the forest and Pewter (a wild Weedle at 704, run), Antidote in the bag at 731; no Potion | | 4/26 |
| Liam | 754 (12:29) | 8 | **4/26** | 8 | yes | Geodude: Bubble, OHKO; Sandshrew: Bubble, Defense Curl, Bubble | 3 | 10/32 Lv 11 |
| Brock | 820 (13:35) | 11 | **10/32** | 10 | yes | Geodude: Bubble, OHKO; Onix: Tackle first (10 -> 5), Bubble, OHKO | 2 | 9/36 Lv 13 (Water Gun learnt) |
| (Pewter) | 886-944 | | | | | no Center, no Potion (mart: Parlyz Heal) | | |
| Colton | 973 (16:08) | 13 | **9/36** | 12 | yes | Water Gun x3, each an OHKO (one crit) | 3 | 11/38 Lv 14 |
| Greg | 1024 (16:59) | 14 | **11/38** | 12 | yes | Water Gun x4, each an OHKO (one crit) | 4 | 13/40 Lv 15 |
| James | 1084 (17:59) | 15 | **13/40** | 13 | yes | Water Gun x2, OHKOs | 2 | 13/40 |
| wild Spearow, Route 3 east | 1119 | 15 | 13/40 | 13 | yes | Tackle (bar ~45 %), Peck 13 -> 10, Poke Ball: caught | 2 | 10/40 |
| (Route 4 Center) | 1150-1171 | | | | | **no heal**: the PC only (HP 10/40 before and after) | | |
| wild Zubat, Mt. Moon 1F | 1182 | 15 | 10/40 | 13 | yes | Bubble (bar 35 %), Leech Life 10 -> 8, Poke Ball: caught | 2 | 8/40 |
| Robby | 1226 (20:22) | 15 | **8/40** | 13 | yes | Water Gun x3, OHKOs | 3 | 10/42 Lv 16, evolves: 15/47 |
| wild Paras, B1F | 1318 | 16 | 15/47 | 15 | yes | Water Gun (not very effective, bar 35 %), Scratch crit 15 -> 10, Poke Ball: caught | 2 | 10/47 |
| Rocket Grunt | 1392 (23:07) | 16 | **10/47** | 15 | yes | Rattata, Zubat: Water Gun, OHKOs (one crit) | 2 | 10/47 |
| Miguel | 1428 (23:43) | 16 | **10/47** | 15 | yes | Grimer: Water Gun (bar 30 %), Pound 10 -> 6, Water Gun; Voltorb: Water Gun (bar 5 %), Charge, Water Gun; Koffing: Water Gun, OHKO | 5 | 11/52 Lv 18 |
| (Cerulean) | 1570-1610 | | | | | Rare Candy, **Center heal** (full HP) | | |
| Misty | 1627 (27:03) | 20 | 56/56 | 18 | no | Staryu: Bite x2; Starmie: Bite, Tackle, Bite x2 (Swift 49 -> 12) | 5 | 15/59 Lv 21 |

### Stream run 18417 (LeafGreen, the current route)

| fight | video (run) | Lv | HP at the first menu | T | in T | what was used | menus | HP after |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| (before Liam) | 9120 | 8 | 6/26 | 8 | | a Rattata caught at 6/26 | | |
| Liam | 9156 (11:46) | 8 | **6/26** | 8 | yes | Geodude: Bubble, OHKO; Sandshrew: Bubble, Defense Curl, Bubble | 3 | 10/30 Lv 10 |
| Brock | 9217 (12:47) | 10 | **10/30** | 10 | yes | Geodude: Bubble, OHKO (Lv 11: 12/32, out of T); Onix: Bind first (12 -> 10, back in T), Bubble (bar 70 %), Bind 10 -> 8, Onix missed, Bubble | 3 | 12/36 Lv 13 (Water Gun) |
| (Pewter mart) | 9322-9350 | | | | | Poke Ball, **4 Potions**, Antidote, Parlyz Heal, 3 Awakenings, Repel; no Center, no Potion used | | |
| Colton | 9384 (15:34) | 13 | **12/36** | 12 | yes | Caterpie, Weedle: Water Gun OHKOs; Caterpie: Tackle (bar 90 %), its Tackle 12 -> 9, Water Gun | 4 | 9/36 |
| Greg | 9433 (16:23) | 13 | **9/36** | 12 | yes | Water Gun x4, OHKOs (one crit) | 4 | 13/40 Lv 15 |
| James | 9498 (17:28) | 15 | **13/40** | 13 | yes | Water Gun x2, OHKOs | 2 | 13/40 |
| wild Mankey, Route 3 | 9535 | 15 | 13/40 | 13 | yes | Bubble (bar 40 %), Leer, Poke Ball: caught | 2 | 13/40 |
| wild Spearow, Route 3 | 9568 | 15 | 13/40 | 13 | yes | Tackle (bar 50 %), Peck 13 -> 9, ball broke out, Peck 9 -> 6, ball: caught | 3 | 6/40 |
| (Route 4 Center) | 9622-9633 | | | | | **no heal**: the Magikarp only (11 s); Persim Berry picked up outside | | |
| Robby | 9664 (20:14) | 15 | **6/40** | 13 | yes | Water Gun x3, OHKOs (one crit) | 3 | 8/42 Lv 16, evolves: 12/46 |
| Rocket Grunt | 9786 (22:16) | 16 | **12/46** | 15 | yes | Rattata, Zubat: Water Gun OHKOs | 2 | 12/46 |
| Miguel | 9822 (22:52) | 16 | **12/46** | 15 | yes | Grimer: Water Gun (bar 35 %), **Disable on Water Gun**, Bubble; Voltorb: Bubble (bar 60 %), Charge, Bubble; Koffing: Water Gun (Disable over), OHKO | 5 | 17/51 Lv 18 |
| (Cerulean) | 9943-9995 | | | | | the hidden Rare Candy, **two candies** eaten in the Center (Lv 18 -> 20, Bite at 19), PC, Center heal; **no mart** | | |
| Misty | 10020 (26:10) | 20 | 56/56 | 18 | no | Staryu: Bite x2; Starmie: Bite, Tackle, Bite x2 (Swift 49 -> 10) | 5 | 12/58 Lv 21 |

## What he does

1. **One poison, then no heal until Cerulean.** In the WR Sammy's Weedle poisons the carry; he walks poisoned
   through the forest and Pewter and cures it with the Antidote at 4/26, just before Liam (STRATEGY.md 4: the Sammy
   rule, "if Sammy poisons you ... leave"). In S18417 he enters Liam at 6/26 (the poison source is before the
   extracted window). From there **no Potion and no Center heal** in either run until the Cerulean Center before
   Misty: the Route 4 Center is entered only for the PC (WR) or the Magikarp (S18417).
2. **Every fight from Liam to Miguel starts in Torrent**: 10 of 10 trainer fights in the WR and 9 of 9 in
   S18417, at 4-13 HP. Water Gun (Bubble before Lv 13) one-shots every bug catcher mon, Robby's, the Rocket's two
   and Koffing: Route 3 + Mt. Moon took **19 menus in the WR and 20 in S18417**, one per foe mon plus Grimer and
   Voltorb (2 each, in Torrent too) and one stray Tackle (S18417 Colton).
3. **The HP stays in the window by itself.** The foe rarely acts: we outspeed and OHKO. The damage he takes is
   incidental (Onix Tackle / Bind 2-5, a Caterpie Tackle 3, Spearow Peck 3-4, Zubat Leech Life 2, Paras crit Scratch
   5, Grimer Pound 4), and level-ups add the max-HP gain to the current HP, so HP and the threshold rise together.
   One level-up pushed him out (S18417 Brock: 10/30 -> 12/32 at Lv 11, T 10); Onix's Bind put him back in.
4. **The wild catches are part of it**: the Route 3 Spearow (and Mankey), the Mt. Moon Zubat and Paras are caught
   in Torrent with one weakening move and take the hits that keep HP low. The WR catches its Spearow on Route 3
   east of James, beside the path; S18417 too.
5. **The lowest HPs he accepts**: 4/26 at Liam (Geodude Tackle max 7, but Bubble OHKOs first), 6/40 at Robby
   (Caterpie Tackle max 4), 8/40 to Robby, 10/47 to the Rocket and Miguel (Rattata's Hyper Fang max 13: he OHKOs
   first), 12/46 to Miguel. Miguel is the one fight where a mon survives Torrent Water Gun (Grimer, Voltorb) and acts
   (Pound, Disable, Charge; Poison Gas would cost max/8 a turn); both runs survived it without a Potion.
6. **Out of Torrent once, on purpose**: Misty is fought at full HP after the Cerulean Center and two Rare Candies
   (Lv 20, Bite), 5 menus in both runs.

## Our played p4-misty against this (`human-run/playbook/DESIGN.md`, "Gap to Main97")

We enter Route 3 at about 40 % HP, heal at the Mt. Moon Center (always: `center_below` 1), and use Potions at
20-30 %: 44 menus from Brock to Misty against his 24. The playbook rules this file motivates are in
`human-run/playbook/DESIGN.md` (phase 9) and the journal `human-run/journal/2026-11-29-14-00-playbook-torrent.md`.
