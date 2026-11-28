# Playbook p7-misty: Squirtle (LeafGreen)

Generated from `playbook.json` by `frlg-human playbook-render`; do not edit by hand. Damage facts: min roll, no crit, every accepted starter at the stated level with no EVs; a condition every accepted starter meets is left out. Stats are as the summary screen shows them.

Scope: power-on to Misty. After Misty the old model (`plans/2013-death-resets.md`) still runs the attempt.

Route: Main97's current LeafGreen route (`video-analysis/STRATEGY.md` 3.3-4) on the controller's walking line (`walk_grass_cost` 400). A death resets the attempt.

After Brock (Main97, STRATEGY.md 4): no grind, no wild fights; Robby fought only at Lv 15 or below; Mega Kick on Staryu. Spearow is required before Misty (human decision, NEXT.md): caught when it appears on Route 3 or 4, else hunted on Route 4 after the tutor; none by the end of Route 4 resets. Cerulean: with cerulean_hidden_candy = 1, take the hidden Rare Candy at (18, 7) (CeruleanCity/map.json) and eat it with the Mt. Moon one after the Center.

## 0. Setup

- Cartridge save with the options: text Fast, battle scene Off, battle style Set, button mode L=A, sound Stereo.
- Title screen: press A 13.68 s after the title fades in (wild seed 51591).
- Starter: Squirtle, Rash or Mild nature, IVs HP >= 5, Atk >= 8, Def >= 5, Spe >= 22, SpA >= 30 (Main97's fitted TID rule, video-analysis/main97-tid-starter.md 4).
- Trainer card in the bedroom: read the ID No., look up its earliest target FRAME >= 8110 (the rule above). No target by FRAME 11807: reset at once (dead ID). Then wait at the ball for the target (about 64 FRAMEs a second) and check the stats screen: not the target, reset.
- Wild seed 51591 means 1 encounter to Sammy, on the third Route 1 crossing (`video-analysis/main97-target-frame.md`). The simulator and the controller write it directly: mGBA reads the title timer 62 cycles off (assumption, DESIGN.md 1).

## 1. Starter and Rival 1 (to `rival-lab`)

A loss is not a blackout: the lab battle heals after a loss (RIVAL_BATTLE_TUTORIAL includes RIVAL_BATTLE_HEAL_AFTER, battle_setup.c:905-915). It costs the rival's exp and prize money.

Trainers, in order:

- **Rival Oaks Lab Bulbasaur** (Bulbasaur Lv 5); facts at Lv 5
  - Bulbasaur Lv 5 [outspeeds; Tackle hits up to 4, crit 8]: if its first 2 turns: Tail Whip (the rival's Defense -1 a whip: lab losses 7.3 -> 2.5 % in the simulator; Main97 whips twice when the rival Growls first, STRATEGY.md 4); else Tackle (5 hits, 95 % acc)

Reset if lost to Rival Oaks Lab Bulbasaur: lost the lab rival (no exp).


## 2. Route 1, the parcel, back north (to `tutorial`)

Expect 1 encounter, on the third crossing (seed 51591).

Fight the one encounter with Tackle (Lv 6, no Bubble yet): 3-7 menus, about +19 s against running, and the carry reaches Colton at Lv 13 with Water Gun (played, DESIGN.md phase 10).

Encounters, by rate:

- Route1 (rate 21):
  - Pidgey 50 %, Lv 2-5: if not poison and not (foe Lv >= 5): fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Tackle (exp: the 15-32 exp close the 14 our carry lacks for Lv 13 (Water Gun) at the end of Brock; Main97 fights this encounter too (S18417 Pidgey Lv 3, 23 exp). Not the 1 % Pidgey Lv 5 (Sand-Attack at 5, level_up_learnsets.h))
  - Rattata 50 %, Lv 2-4: if not poison and not (foe Lv >= 5): fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Tackle (exp: the 15-32 exp close the 14 our carry lacks for Lv 13 (Water Gun) at the end of Brock; Main97 fights this encounter too (S18417 Pidgey Lv 3, 23 exp). Not the 1 % Pidgey Lv 5 (Sand-Attack at 5, level_up_learnsets.h))

Route choice `viridian-center`: take it if HP <= 0 % (after the Route 1 fight: a free heal for Sammy, Liam and Brock (the Potions are the binding resource before the Pewter mart)).


## 3. Route 2 and Viridian Forest (to `forest-north`)

Sammy rule (Main97): poisoned by Sammy means no bug catches; otherwise catch both bugs on the way.

Encounters, by rate:

- Route2 (rate 21):
  - Pidgey 45 %, Lv 2-5: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Bubble; else run
  - Rattata 45 %, Lv 2-5: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Bubble; else run
  - Caterpie 5 %, Lv 4-5: if not poison: catch: Bubble while the bar is above 60 %, then Poke Ball (up to 2); if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Bubble; else run
  - Weedle 5 %, Lv 4-5: if not poison: catch: Bubble while the bar is above 60 %, then Poke Ball (up to 2); if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Bubble; else run
- Viridian Forest (rate 14):
  - Caterpie 40 %, Lv 3-5: if not poison: catch: Bubble while the bar is above 60 %, then Poke Ball (up to 2); if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Bubble; else run
  - Weedle 40 %, Lv 3-5: if not poison: catch: Bubble while the bar is above 60 %, then Poke Ball (up to 2); if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Bubble; else run
  - Metapod 10 %, Lv 4-6: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Bubble; else run
  - Kakuna 5 %, Lv 5: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Bubble; else run
  - Pikachu 5 %, Lv 3-5: run (caught later (Power Plant))

Trainers, in order:

- **Bug Catcher Rick** (Weedle Lv 6, Caterpie Lv 6), optional: fight if Lv <= 0; facts at Lv 6 (exp for Bubble (Lv 7) before Sammy: with seed 51591 there is one Route 1 encounter)
  - Weedle Lv 6 [outspeeds if Spe >= 12; Poison Sting hits up to 4, crit 9]: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Bubble (4 hits; 3 hits in Torrent)
  - Caterpie Lv 6 [outspeeds; Tackle hits up to 4, crit 8]: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Bubble (5 hits; 3 hits in Torrent)
- **Bug Catcher Sammy** (Weedle Lv 9); facts at Lv 7
  - before: if HP <= 10: Potion
  - Weedle Lv 9 [slower; Poison Sting hits up to 4, crit 9]: if poison and HP <= 8 and 1+ Potion: Potion (poisoned: Poison Sting (up to 4, crit 9) plus the tick (max HP / 8, battle_util.c:805-813) can take this much in one turn); if HP <= 40 % and 1+ Potion: Potion (in-battle heal); if its first turn and not (Lv >= 7): Tail Whip (Lv 6 has Tackle only (Bubble at Lv 7, level_up_learnsets.h): Weedle's Defense -1 a whip); if not (Lv >= 7): Tackle (7 hits, 95 % acc); else Bubble (6 hits; 4 hits in Torrent)

At the end: if poison and HP <= 99: Antidote (Sammy's poison: cure at the forest exit rather than walk it down to Pewter (the walk to the gym costs about 22 HP, 1 HP every 4 steps, decompiled/src/field_poison.c:93-118)).


## 4. Pewter Gym: Liam and Brock (to `brock`)

No Center, no heal in the gym (Main97). Torrent at Brock: a poisoned carry walks down before the fight.

Main97 enters Liam at 4-6 HP and Brock at 10 HP, in Torrent, after walking Sammy's poison down (video-analysis/main97-torrent.md). The rules keep his poison walk before Liam (liam_steer_hp; 99 = off) and Brock; the simulator finds no gain in lower Liam / Brock heals at our level (pbsim --opt, DESIGN.md phase 9).

Trainers, in order:

- **Camper Liam** (Geodude Lv 10, Sandshrew Lv 11); facts at Lv 11
  - before: if poison: walk poisoned down to 99 HP (Torrent entry (Main97 WR: 17/26 poisoned after Sammy, Antidote at 4/26, video-analysis/main97-torrent.md)); if poison: Antidote; if HP <= 14: Potion
  - Geodude Lv 10 [outspeeds; Tackle hits up to 7, crit 14]: if HP <= 45 % and 1+ Potion: Potion (in-battle heal); else Bubble (OHKO)
  - Sandshrew Lv 11 [outspeeds; Scratch hits up to 7, crit 14]: if HP <= 45 % and 1+ Potion: Potion (in-battle heal); else Bubble (3 hits; 2 hits in Torrent)
- **Leader Brock** (Geodude Lv 12, Onix Lv 14); facts at Lv 12
  - before: if poison: walk poisoned down to 11 HP (Torrent entry); if poison: Antidote; if HP <= 9: Potion
  - Geodude Lv 12 [outspeeds; Tackle hits up to 7, crit 14]:
    - if HP <= 40 % and 1+ Potion: Potion (in-battle heal)
    - if in Torrent (HP <= 1/3): Water Gun (OHKO in Torrent)
    - else: Bubble (2 hits; OHKO in Torrent)
  - Onix Lv 14 [slower; Rock Tomb hits up to 12, crit 24]:
    - if HP <= 40 % and 1+ Potion: Potion (in-battle heal)
    - if its first turn and HP <= 0: Withdraw (Rock Tomb range)
    - if in Torrent (HP <= 1/3): Water Gun (OHKO in Torrent)
    - else: Bubble (2 hits)

Reset if timer >= 17:40: Brock too slow.


## 5. Pewter Mart, Route 3 to the Mt. Moon Center (to `mt-moon-pc`)

No Spearow hunt here: the controller's Route 3 hunt walks most of the route first (about 120 s of detour, calib v4) and two of four played hunts ended in field-poison faints; the Route 4 hunt is the one (pbsp-h3/h4 runs, 2026-11-28).

Torrent (HP <= max / 3, pokemon.c:2500-2501): Water Gun one-shots every Route 3 bug in Torrent and needs 2 out of it (facts below). Main97 fights all three at 9-13 HP and never heals (main97-torrent.md). Here: no heal after Brock; a Potion only below 15 % before a fight or 20 % in it, so the carry stays in Torrent once the foes bring it there. The window is: in Torrent, and above the foe's worst hit (in brackets per mon).

Encounters, by rate:

- Route3 (rate 21):
  - Spearow 35 %, Lv 6-8: if none owned: catch (if HP <= 10 and 1+ Potion: Potion (in-battle heal (exact HP: the Mt. Moon Center heals after))): Tackle while the bar is above 50 %, then Poke Ball (up to 5) (the Farfetch'd trade (ingame_trades.h:66-80): required before Misty); if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun; else run
  - Pidgey 30 %, Lv 6-7: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun; else run
  - Nidoran F 14 %, Lv 6-7: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun; else run
  - Jigglypuff 10 %, Lv 3-7: run
  - Mankey 10 %, Lv 7: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun; else run
  - Nidoran M 1 %, Lv 6: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun; else run

Hunt if 1+ Poke Ball (right after Bug Catcher James): walk the Route3 grass for Spearow until caught, at most 600 s (Main97's Spearow (WR video 1113-1146, stream run 18417 video 9525-9606; video-analysis/main97-spearow.md): the grass south of the path between James and Lass Robin, entered right after James; 35 % of Route 3 encounters, Lv 6-8; the Mt. Moon Center heals the damage). First: if HP <= 6: Potion.

Trainers, in order:

- **Bug Catcher Colton** (Caterpie Lv 10, Weedle Lv 10, Caterpie Lv 10); facts at Lv 13
  - before: if HP <= 15 %: Potion
  - Caterpie Lv 10 [outspeeds; Tackle hits up to 4, crit 8]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); if not in Torrent and HP <= 0 % and HP >= 10: Tackle (4 hits; 3 hits if Atk >= 20, 95 % acc) (stall into Torrent: let it hit (Main97, video-analysis/main97-torrent.md)); else Water Gun (2 hits; OHKO in Torrent if SpA >= 24)
  - Weedle Lv 10 [outspeeds; Poison Sting hits up to 4, crit 9]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits; OHKO in Torrent)
  - Caterpie Lv 10 [outspeeds; Tackle hits up to 4, crit 8]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); if not in Torrent and HP <= 0 % and HP >= 10: Tackle (4 hits; 3 hits if Atk >= 20, 95 % acc) (stall into Torrent: let it hit (Main97, video-analysis/main97-torrent.md)); else Water Gun (2 hits; OHKO in Torrent if SpA >= 24)
- **Bug Catcher Greg** (Weedle Lv 9, Kakuna Lv 9, Caterpie Lv 9, Metapod Lv 9); facts at Lv 14
  - before: if HP <= 15 %: Potion
  - Weedle Lv 9 [outspeeds; Poison Sting hits up to 4, crit 9]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits; OHKO in Torrent)
  - Kakuna Lv 9 [outspeeds]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits; OHKO in Torrent)
  - Caterpie Lv 9 [outspeeds; Tackle hits up to 3, crit 6]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); if not in Torrent and HP <= 0 % and HP >= 10: Tackle (4 hits; 3 hits if Atk >= 20, 95 % acc) (stall into Torrent: let it hit (Main97, video-analysis/main97-torrent.md)); else Water Gun (OHKO)
  - Metapod Lv 9 [outspeeds]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits; OHKO in Torrent)
- **Bug Catcher James** (Caterpie Lv 11, Metapod Lv 11); facts at Lv 15
  - before: if HP <= 15 %: Potion
  - Caterpie Lv 11 [outspeeds; Tackle hits up to 4, crit 8]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); if not in Torrent and HP <= 0 % and HP >= 10: Tackle (3 hits, 95 % acc) (stall into Torrent: let it hit (Main97, video-analysis/main97-torrent.md)); else Water Gun (2 hits; OHKO in Torrent)
  - Metapod Lv 11 [outspeeds]: if HP <= 20 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits; OHKO in Torrent)

Route choice `mt-moon-center`: take it if (HP <= 100 % or Water Gun PP <= 10 or poison and not (1+ Antidote)) (the Route 4 Center at Mt. Moon's entrance: HP, PP, status).

At the end: if poison: Antidote; if HP <= 15 %: Potion.

Target HP at the end: >= 0.15 (of max HP, after the Pokemon Center decision; in Torrent is fine).


## 6. Mt. Moon (to `miguel`)

Repel on (the controller's `repel_on`).

Out of Torrent: the Route 4 Center heals to full (center_below 1). Main97 skips that heal and fights Robby, the Rocket and Miguel at 6-12 HP in Torrent; in the simulator, at our carry's level, the Rocket's Rattata (Quick Attack first, Hyper Fang) and Miguel (Poison Gas, Disable) kill too often: skipping the heal scored 2771-2781 against 2481 s per Misty (DESIGN.md phase 9). Heal before the Rocket below 60 % and before Miguel below 90 %.

Encounters, by rate:

- Mt Moon 1f (rate 7):
  - Zubat 69 %, Lv 7-10: run
  - Geodude 25 %, Lv 7-9: run
  - Paras 5 %, Lv 8: run
  - Clefairy 1 %, Lv 8: run
- Mt Moon B1f (rate 5):
  - Paras 100 %, Lv 5-10: run
- Mt Moon B2f (rate 7):
  - Zubat 49 %, Lv 8-11: run
  - Geodude 30 %, Lv 9-10: run
  - Paras 15 %, Lv 10-12: run
  - Clefairy 6 %, Lv 10-12: run

Trainers, in order:

- **Bug Catcher Robby** (Caterpie Lv 10, Metapod Lv 10, Caterpie Lv 10), optional: fight if Lv <= 15; facts at Lv 15 (not forced: Mt. Moon forces only the B2F Rocket and Miguel (forced-audit.md, MtMoon_1F/map.json))
  - before: if HP <= 0 %: Potion
  - Caterpie Lv 10 [outspeeds; Tackle hits up to 4, crit 8]: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); if not in Torrent and HP <= 0 % and HP >= 10: Tackle (3 hits, 95 % acc) (stall into Torrent: let it hit (Main97, video-analysis/main97-torrent.md)); else Water Gun (2 hits; OHKO in Torrent)
  - Metapod Lv 10 [outspeeds]: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits; OHKO in Torrent)
  - Caterpie Lv 10 [outspeeds; Tackle hits up to 4, crit 8]: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); if not in Torrent and HP <= 0 % and HP >= 10: Tackle (3 hits, 95 % acc) (stall into Torrent: let it hit (Main97, video-analysis/main97-torrent.md)); else Water Gun (2 hits; OHKO in Torrent)
- **Team Rocket Grunt** (Rattata Lv 13, Zubat Lv 13); facts at Lv 16
  - before: if HP <= 60 %: Potion
  - Rattata Lv 13 [outspeeds; Hyper Fang hits up to 13, crit 27]: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits; OHKO in Torrent)
  - Zubat Lv 13 [outspeeds; Astonish hits up to 4, crit 8]: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits; OHKO in Torrent)
- **Super Nerd Miguel** (Grimer Lv 12, Voltorb Lv 12, Koffing Lv 12); facts at Lv 17
  - before: if HP <= 90 %: Potion
  - Grimer Lv 12 [outspeeds; Pound hits up to 5, crit 10]: if poison and HP <= 0 and 1+ Potion: Potion (Poison Gas / Smog: max HP / 8 a turn, battle_util.c:805-813); if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun (3 hits; 2 hits in Torrent)
  - Voltorb Lv 12 [Tackle hits up to 3, crit 6]: if poison and HP <= 0 and 1+ Potion: Potion (Poison Gas / Smog: max HP / 8 a turn, battle_util.c:805-813); if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits)
  - Koffing Lv 12 [outspeeds; Tackle hits up to 5, crit 10]: if poison and HP <= 0 and 1+ Potion: Potion (Poison Gas / Smog: max HP / 8 a turn, battle_util.c:805-813); if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun (2 hits)

At the end: if poison: Antidote; if HP <= 30 %: Potion.


## 7. Route 4 and the Mega Kick tutor (to `mega-kick`)

Spearow is required before Misty (human decision): hunt Route 4 until one is caught; with none at the end, reset.

Encounters, by rate:

- Route4 (rate 21):
  - Rattata 35 %, Lv 8-12: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun (exp); else run
  - Spearow 35 %, Lv 8-12: if none owned: catch (if HP <= 25 % and 1+ Potion: Potion (in-battle heal)): Tackle while the bar is above 50 %, then Poke Ball (up to 5) (the Farfetch'd trade (ingame_trades.h:66-80): required before Misty); if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun (exp); else run
  - Sandshrew 25 %, Lv 6-12: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun (exp); else run
  - Mankey 5 %, Lv 10-12: if not poison and HP >= 110 % and Lv <= 20: fight: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Water Gun (exp); else run

Hunt if 1+ Poke Ball (after `mega-kick`): walk the Route4 grass for Spearow until caught, at most 600 s (35 % of Route 4 encounters, Lv 8-12; the Cerulean Center heals after). First: if HP <= 30 %: Potion.

Grind if Lv <= 0 and HP >= 110 % (after `mega-kick`): walk the Route4 grass for 60 s, encounters as above (exp for Bite (Lv 19)).

At the end: if poison: Antidote; if HP <= 30 %: Potion.

Reset if no Spearow yet: no Spearow.


## 8. Cerulean, Misty (to `misty`)

With cerulean_mart = 0: no Cerulean mart before Misty (Main97 walks from the Center to the gym, video-analysis/main97-torrent.md); the Awakenings and 2 Antidotes are bought at the Pewter mart (PewterCity_Mart/scripts.inc:27,29).

Trainers, in order:

- **Swimmer Male Luis** (Horsea Lv 16, Shellder Lv 16), optional: fight if Lv <= 0; facts at Lv 18 (exp for Bite (Lv 19))
  - before: if HP <= 30 %: Potion
  - Horsea Lv 16 [outspeeds; Bubble hits up to 3, crit 6]: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Tackle (6 hits; 5 hits if Atk >= 30, 95 % acc)
  - Shellder Lv 16 [outspeeds; Tackle hits up to 6, crit 12]: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Tackle (7 hits; 6 hits if Atk >= 33, 95 % acc)
- **Picnicker Diana** (Goldeen Lv 19), optional: fight if Lv <= 0; facts at Lv 18 (exp for Bite (Lv 19))
  - before: if HP <= 30 %: Potion
  - Goldeen Lv 19 [outspeeds; Horn Attack hits up to 13, crit 26]: if HP <= 30 % and 1+ Potion: Potion (in-battle heal); else Mega Kick (3 hits; 2 hits if Atk >= 32, 75 % acc)
- **Leader Misty** (Staryu Lv 18, Starmie Lv 21); facts at Lv 19
  - before: if HP <= 50 %: Potion
  - Staryu Lv 18 [slower; Water Pulse hits up to 9, crit 18]:
    - if HP <= 50 % and 1+ Potion: Potion (in-battle heal)
    - if Lv >= 19: Mega Kick (2 hits, 75 % acc)
    - else: Water Gun (6 hits; 4 hits in Torrent)
  - Starmie Lv 21 [slower; Swift hits up to 16, crit 32]:
    - if HP <= 50 % and 1+ Potion: Potion (in-battle heal)
    - if Lv >= 19: Bite (3 hits)
    - else: Mega Kick (4 hits, 75 % acc)

Reset if timer >= 36:40: Misty too slow.


## Parameters

- `ball_hit` = 0.5
- `battle_potion_below` = 0.3
- `brock_heal_hp` = 9
- `brock_potion_below` = 0.4
- `brock_reset_s` = 1060
- `brock_steer_hp` = 11
- `bug_balls` = 2
- `bug_throw_below` = 0.6
- `center_below` = 1
- `cerulean_hidden_candy` = 1
- `cerulean_mart` = 0
- `field_heal_below` = 0.3
- `fight_until_level` = 20
- `forest_cure_hp` = 99
- `forest_fight_above` = 1.1
- `grind_if_level_le` = 0
- `grind_s` = 60
- `gym_trainers_if_level_le` = 0
- `lab_loss_reset_s` = 0
- `lab_tail_whips` = 2
- `liam_heal_hp` = 14
- `liam_potion_below` = 0.45
- `liam_steer_hp` = 99
- `miguel_heal_below` = 0.9
- `miguel_poison_hp` = 0
- `miguel_potion_below` = 0.3
- `misty_heal_below` = 0.5
- `misty_potion_below` = 0.5
- `misty_reset_s` = 2200
- `mtmoon_end_heal_below` = 0.3
- `mtmoon_heal_below` = 0
- `mtmoon_potion_below` = 0.3
- `onix_withdraw_hp` = 0
- `rick_if_level_le` = 0
- `robby_if_level_le` = 15
- `rocket_heal_below` = 0.6
- `route1_fight_above` = 0
- `route3_end_heal_below` = 0.15
- `route3_heal_below` = 0.15
- `route3_hunt_heal_hp` = 6
- `route3_hunt_min_hp` = 0
- `route3_hunt_s` = 600
- `route3_potion_below` = 0.2
- `route3_spearow_potion_hp` = 10
- `sammy_heal_hp` = 10
- `sammy_poison_potion_hp` = 8
- `sammy_potion_below` = 0.4
- `sammy_tail_whips` = 1
- `spearow_balls` = 5
- `spearow_catch_hp` = 0
- `spearow_hunt_heal` = 0.3
- `spearow_hunt_s` = 600
- `spearow_potion_below` = 0.25
- `spearow_throw_below` = 0.5
- `stall_below` = 0
- `stall_floor_hp` = 10
- `staryu_kick_from_level` = 19
- `title_hit` = 0.5
- `trainer_heal_below` = 0.3
- `viridian_center_below` = 0
- `wild_fight_above` = 1.1
