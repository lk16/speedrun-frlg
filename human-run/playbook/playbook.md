# Playbook p1-misty: Squirtle (LeafGreen)

Generated from `playbook.json` by `frlg-human playbook-render`; do not edit by hand. Damage facts: min roll, no crit, every accepted starter at the stated level with no EVs; a condition every accepted starter meets is left out. Stats are as the summary screen shows them.

Scope: power-on to Misty. After Misty the old model (`plans/2013-death-resets.md`) still runs the attempt.

Route: Main97's current LeafGreen route (`video-analysis/STRATEGY.md` 3.3-4) on the controller's walking line (`walk_grass_cost` 400). A death resets the attempt.

## 0. Setup

- Cartridge save with the options: text Fast, battle scene Off, battle style Set, button mode L=A, sound Stereo.
- Title screen: press A 13.68 s after the title fades in (wild seed 51591).
- Starter: Squirtle, Rash or Mild nature, IVs HP >= 15, Spe >= 25, SpA >= 29, SpD >= 15 (starter-manip model of plan 2013 until the TID check lands).
- Wild seed 51591 means 1 encounter to Sammy, on the third Route 1 crossing (`video-analysis/main97-target-frame.md`). The simulator and the controller write it directly: mGBA reads the title timer 62 cycles off (assumption, DESIGN.md 1).
- Read the trainer ID on the trainer card in the bedroom; it picks the starter target (TID check, pending).

## 1. Starter and Rival 1 (to `rival-lab`)

Trainers, in order:

- **Rival Oaks Lab Bulbasaur** (Bulbasaur Lv 5); facts at Lv 5
  - Bulbasaur Lv 5 [outspeeds]: Tackle (7 hits; 5 hits if Atk >= 10, 95 % acc)


## 2. Route 1, the parcel, back north (to `tutorial`)

Expect 1 encounter, on the third crossing (seed 51591).

Encounters, by rate:

- Route1 (rate 21):
  - Pidgey 50 %, Lv 2-5: fight: Bubble (exp)
  - Rattata 50 %, Lv 2-4: fight: Bubble (exp)


## 3. Route 2 and Viridian Forest (to `forest-north`)

Sammy rule (Main97): poisoned by Sammy means no bug catches; otherwise catch both bugs on the way.

Encounters, by rate:

- Route2 (rate 21):
  - Pidgey 45 %, Lv 2-5: if Lv <= 16: fight: Bubble; else run
  - Rattata 45 %, Lv 2-5: if Lv <= 16: fight: Bubble; else run
  - Caterpie 5 %, Lv 4-5: if not poison: catch: Bubble while the bar is above 60 %, then Poke Ball (up to 2); if Lv <= 16: fight: Bubble; else run
  - Weedle 5 %, Lv 4-5: if not poison: catch: Bubble while the bar is above 60 %, then Poke Ball (up to 2); if Lv <= 16: fight: Bubble; else run
- Viridian Forest (rate 14):
  - Caterpie 40 %, Lv 3-5: if not poison: catch: Bubble while the bar is above 60 %, then Poke Ball (up to 2); if Lv <= 16: fight: Bubble; else run
  - Weedle 40 %, Lv 3-5: if not poison: catch: Bubble while the bar is above 60 %, then Poke Ball (up to 2); if Lv <= 16: fight: Bubble; else run
  - Metapod 10 %, Lv 4-6: if Lv <= 16: fight: Bubble; else run
  - Kakuna 5 %, Lv 5: if Lv <= 16: fight: Bubble; else run
  - Pikachu 5 %, Lv 3-5: run (caught later (Power Plant))

Trainers, in order:

- **Bug Catcher Sammy** (Weedle Lv 9); facts at Lv 7
  - Weedle Lv 9 [slower]: Bubble (6 hits)


## 4. Pewter Gym: Liam and Brock (to `brock`)

No Center, no heal in the gym (Main97). Torrent at Brock: a poisoned carry walks down before the fight.

Trainers, in order:

- **Camper Liam** (Geodude Lv 10, Sandshrew Lv 11); facts at Lv 11
  - Geodude Lv 10 [outspeeds]: Bubble (OHKO)
  - Sandshrew Lv 11 [outspeeds]: Bubble (3 hits)
- **Leader Brock** (Geodude Lv 12, Onix Lv 14); facts at Lv 12
  - before: if poison: walk poisoned down to 11 HP (Torrent entry); if poison: Antidote
  - Geodude Lv 12 [outspeeds]:
    - if in Torrent (HP <= 1/3): Water Gun (OHKO in Torrent)
    - else: Bubble (2 hits)
  - Onix Lv 14 [slower]:
    - if its first turn and HP <= 11: Withdraw (Rock Tomb range)
    - if in Torrent (HP <= 1/3): Water Gun (OHKO in Torrent)
    - else: Bubble (2 hits)

Reset if timer >= 16:40: Brock too slow.


## 5. Pewter Mart, Route 3 to the Mt. Moon Center (to `mt-moon-pc`)

Encounters, by rate:

- Route3 (rate 21):
  - Spearow 35 %, Lv 6-8: catch: Tackle while the bar is above 50 %, then Poke Ball (up to 3) (the Farfetch'd trade)
  - Pidgey 30 %, Lv 6-7: if Lv <= 16: fight: Water Gun; else run
  - Nidoran F 14 %, Lv 6-7: if Lv <= 16: fight: Water Gun; else run
  - Jigglypuff 10 %, Lv 3-7: run
  - Mankey 10 %, Lv 7: if Lv <= 16: fight: Water Gun; else run
  - Nidoran M 1 %, Lv 6: if Lv <= 16: fight: Water Gun; else run

Trainers, in order:

- **Bug Catcher Colton** (Caterpie Lv 10, Weedle Lv 10, Caterpie Lv 10); facts at Lv 13
  - Caterpie Lv 10 [outspeeds]: Water Gun (2 hits)
  - Weedle Lv 10 [outspeeds]: Water Gun (2 hits)
  - Caterpie Lv 10 [outspeeds]: Water Gun (2 hits)
- **Bug Catcher Greg** (Weedle Lv 9, Kakuna Lv 9, Caterpie Lv 9, Metapod Lv 9); facts at Lv 14
  - Weedle Lv 9 [outspeeds]: Water Gun (2 hits)
  - Kakuna Lv 9 [outspeeds]: Water Gun (2 hits)
  - Caterpie Lv 9 [outspeeds]: Water Gun (OHKO)
  - Metapod Lv 9 [outspeeds]: Water Gun (2 hits)
- **Bug Catcher James** (Caterpie Lv 11, Metapod Lv 11); facts at Lv 15
  - Caterpie Lv 11 [outspeeds]: Water Gun (2 hits)
  - Metapod Lv 11 [outspeeds]: Water Gun (2 hits)


## 6. Mt. Moon (to `miguel`)

Repel on (the controller's `repel_on`).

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

- **Bug Catcher Robby** (Caterpie Lv 10, Metapod Lv 10, Caterpie Lv 10); facts at Lv 15
  - Caterpie Lv 10 [outspeeds]: Water Gun (2 hits)
  - Metapod Lv 10 [outspeeds]: Water Gun (2 hits)
  - Caterpie Lv 10 [outspeeds]: Water Gun (2 hits)
- **Team Rocket Grunt** (Rattata Lv 13, Zubat Lv 13); facts at Lv 16
  - Rattata Lv 13 [outspeeds]: Water Gun (2 hits)
  - Zubat Lv 13 [outspeeds]: Water Gun (2 hits)
- **Super Nerd Miguel** (Grimer Lv 12, Voltorb Lv 12, Koffing Lv 12); facts at Lv 17
  - Grimer Lv 12 [outspeeds]: Water Gun (3 hits)
  - Voltorb Lv 12: Water Gun (2 hits)
  - Koffing Lv 12 [outspeeds]: Water Gun (2 hits)


## 7. Route 4, Mega Kick, Cerulean, Misty (to `misty`)

Encounters, by rate:

- Route4 (rate 21):
  - Rattata 35 %, Lv 8-12: run
  - Spearow 35 %, Lv 8-12: catch: Tackle while the bar is above 50 %, then Poke Ball (up to 3)
  - Sandshrew 25 %, Lv 6-12: run
  - Mankey 5 %, Lv 10-12: run

Hunt (after `mega-kick`): walk the Route4 grass for Spearow until caught, at most 60 s (35 % of Route 4 encounters).

Trainers, in order:

- **Leader Misty** (Staryu Lv 18, Starmie Lv 21); facts at Lv 20
  - before: if HP <= 50 %: Potion
  - Staryu Lv 18 [slower]:
    - if HP <= 12 and 1+ Potion: Potion
    - else: Mega Kick (2 hits; OHKO if Atk >= 35, 75 % acc)
  - Starmie Lv 21 [slower]:
    - if HP <= 12 and 1+ Potion: Potion
    - else: Bite (3 hits)

Reset if timer >= 31:40: Misty too slow.


## Parameters

- `brock_reset_s` = 1000
- `brock_steer_hp` = 11
- `bug_balls` = 2
- `bug_throw_below` = 0.6
- `fight_until_level` = 16
- `misty_heal_below` = 0.5
- `misty_potion_hp` = 12
- `misty_reset_s` = 1900
- `onix_withdraw_hp` = 11
- `spearow_balls` = 3
- `spearow_hunt_s` = 60
- `spearow_throw_below` = 0.5
