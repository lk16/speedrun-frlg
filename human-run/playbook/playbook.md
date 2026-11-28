# Playbook p7-ext: Squirtle, LeafGreen

What to do, stretch by stretch. Why each rule is there (sources, simulator numbers, the parameters) is in `playbook-notes.md`. Generated from `playbook.json` by `frlg-human playbook-render`: do not edit by hand.

Reading it: rules apply left to right, the first that fits wins; HP is your lead's; a Potion rule needs one in the bag. Damage facts hold for every accepted starter at the stated level (min roll, no crit); "[faster; Tackle <= 7, crit 14]" is who moves first and the foe's hardest hit.

- Scope: power-on to the second Hall of Fame.
- After Brock: no grind, no wild fights; Robby fought only at Lv 15 or below; Mega Kick on Staryu.

## Setup

- Save with the options: text Fast, battle scene Off, battle style Set, button mode L=A, sound Stereo.
- Title screen: press A 13.68 s after the title fades in (wild seed 51591).
- Bedroom: read the ID No. on the trainer card and look up its earliest FRAME >= 8110 for Squirtle, Rash or Mild, IVs HP >= 5, Atk >= 8, Def >= 5, Spe >= 22, SpA >= 30. None by FRAME 11807: reset (dead ID).
- At the ball: wait for that FRAME (about 64 a second), then check the summary; not the target: reset.
- Wild seed 51591 means 1 encounter to Sammy, on the third Route 1 crossing.

## 1. Starter and Rival 1

A loss is not a blackout: the lab battle heals after a loss.

- **Rival** (you Lv 5): Bulbasaur Lv 5 [faster; Tackle <= 4, crit 8]: if its first 2 turns: Tail Whip; else Tackle (5 hits, 95 % acc)
- **Reset** if lost to Rival.

## 2. Route 1, the parcel, back north

Expect 1 encounter, on the third crossing.

- Wild, Route 1:
  - Pidgey 50 % Lv 2-5, Rattata 50 % Lv 2-4: if not poisoned and foe Lv <= 4: fight (if HP <= 30 %: Potion; else Tackle); else run
- Viridian Center: skip.

## 3. Route 2 and Viridian Forest

Sammy rule: poisoned by Sammy means no bug catches; otherwise catch both bugs on the way.

- Wild, Route 2:
  - run: Pidgey 45 %, Rattata 45 %
  - Caterpie 5 % Lv 4-5, Weedle 5 % Lv 4-5: if not poisoned and none owned: catch it (Bubble while its bar is above 60 %, then up to 2 Poké Balls); else run
- Wild, Viridian Forest:
  - Caterpie 40 % Lv 3-5, Weedle 40 % Lv 3-5: if not poisoned and none owned: catch it (Bubble while its bar is above 60 %, then up to 2 Poké Balls); else run
  - run: Metapod 10 %, Kakuna 5 %, Pikachu 5 %
- Skip Bug Catcher Rick.
- **Bug Catcher Sammy** (you Lv 6). Before: if HP <= 10: Potion. Weedle Lv 9 [slower; Poison Sting <= 4, crit 9]: if poisoned and HP <= 8: Potion; if HP <= 30 %: Potion; if its first turn and Lv <= 6: Tail Whip; if Lv <= 6: Tackle (7 hits, 95 % acc); else Bubble (6 hits)
- End: if poisoned: Antidote.

## 4. Pewter Gym: Liam and Brock

No Center, no heal in the gym.

- **Camper Liam** (you Lv 11). Before: if poisoned: Antidote; if HP <= 14: Potion. In battle, first: if HP <= 45 %: Potion.
  - Geodude Lv 10 [faster; Tackle <= 7, crit 14]: Bubble (OHKO)
  - Sandshrew Lv 11 [faster; Scratch <= 7, crit 14]: Bubble (3 hits; 2 hits in Torrent)
- **Leader Brock** (you Lv 12). Before: if poisoned: walk down to 11 HP; if poisoned: Antidote; if HP <= 9: Potion. In battle, first: if HP <= 40 %: Potion.
  - Geodude Lv 12 [faster; Tackle <= 7, crit 14]: if in Torrent: Water Gun (OHKO); else Bubble (2 hits; OHKO in Torrent)
  - Onix Lv 14 [slower; Rock Tomb <= 12, crit 24]: if in Torrent: Water Gun (OHKO); else Bubble (2 hits)
- **Reset** if timer >= 17:40.

## 5. Pewter Mart, Route 3 to the Mt. Moon Center

Torrent: Water Gun one-shots every Route 3 bug in Torrent and needs 2 out of it.

- In every battle, first: if HP <= 20 %: Potion.
- Wild, Route 3:
  - Spearow 35 % Lv 6-8: if none owned: catch it (if HP <= 10: Potion; Tackle while its bar is above 50 %, then up to 5 Poké Balls); else run
  - run: Pidgey 30 %, Nidoran♀ 14 %, Jigglypuff 10 %, Mankey 10 %, Nidoran♂ 1 %
- **Bug Catcher Colton** (you Lv 13). Before: if HP <= 15 %: Potion.
  - Caterpie Lv 10 [faster; Tackle <= 4, crit 8]: Water Gun (2 hits; OHKO in Torrent if SpA >= 24)
  - Weedle Lv 10 [faster; Poison Sting <= 4, crit 9]: Water Gun (2 hits; OHKO in Torrent)
  - Caterpie Lv 10 [faster; Tackle <= 4, crit 8]: Water Gun (2 hits; OHKO in Torrent if SpA >= 24)
- **Bug Catcher Greg** (you Lv 14). Before: if HP <= 15 %: Potion.
  - Weedle Lv 9 [faster; Poison Sting <= 4, crit 9]: Water Gun (2 hits; OHKO in Torrent)
  - Kakuna Lv 9 [faster]: Water Gun (2 hits; OHKO in Torrent)
  - Caterpie Lv 9 [faster; Tackle <= 3, crit 6]: Water Gun (OHKO)
  - Metapod Lv 9 [faster]: Water Gun (2 hits; OHKO in Torrent)
- **Bug Catcher James** (you Lv 15). Before: if HP <= 15 %: Potion.
  - Caterpie Lv 11 [faster; Tackle <= 4, crit 8]: Water Gun (2 hits; OHKO in Torrent)
  - Metapod Lv 11 [faster]: Water Gun (2 hits; OHKO in Torrent)
- **Hunt Spearow** right after Bug Catcher James, if 1+ Poké Ball, while none owned: walk the Route 3 grass until caught, at most 600 s. First: if HP <= 6: Potion.
- Mt. Moon Center: go.
- End: if poisoned: Antidote; if HP <= 15 %: Potion; target HP >= 15 %.

## 6. Mt. Moon

Repel on. Out of Torrent: the Route 4 Center heals to full.

- In every battle, first: if HP <= 30 %: Potion.
- Wild (Mt. Moon 1F, Mt. Moon B1F, Mt. Moon B2F): run from everything.
- **Bug Catcher Robby** (you Lv 15), only if Lv <= 15
  - Caterpie Lv 10 [faster; Tackle <= 4, crit 8]: Water Gun (2 hits; OHKO in Torrent)
  - Metapod Lv 10 [faster]: Water Gun (2 hits; OHKO in Torrent)
  - Caterpie Lv 10 [faster; Tackle <= 4, crit 8]: Water Gun (2 hits; OHKO in Torrent)
- **Team Rocket Grunt** (you Lv 16). Before: if HP <= 60 %: Potion.
  - Rattata Lv 13 [faster; Hyper Fang <= 13, crit 27]: Water Gun (2 hits; OHKO in Torrent)
  - Zubat Lv 13 [faster; Astonish <= 4, crit 8]: Water Gun (2 hits; OHKO in Torrent)
- **Super Nerd Miguel** (you Lv 17). Before: if HP <= 90 %: Potion.
  - Grimer Lv 12 [faster; Pound <= 5, crit 10]: Water Gun (3 hits; 2 hits in Torrent)
  - Voltorb Lv 12 [Tackle <= 3, crit 6]: Water Gun (2 hits)
  - Koffing Lv 12 [faster; Tackle <= 5, crit 10]: Water Gun (2 hits)
- End: if poisoned: Antidote; if HP <= 30 %: Potion.

## 7. Route 4 and the Mega Kick tutor

Spearow is required before Misty: hunt Route 4 until one is caught; with none at the end, reset.

- Wild, Route 4:
  - run: Rattata 35 %, Sandshrew 25 %, Mankey 5 %
  - Spearow 35 % Lv 8-12: if none owned: catch it (if HP <= 25 %: Potion; Tackle while its bar is above 50 %, then up to 5 Poké Balls); else run
- **Hunt Spearow** after the mega kick, if 1+ Poké Ball, while none owned: walk the Route 4 grass until caught, at most 600 s. First: if HP <= 30 %: Potion.
- End: if poisoned: Antidote; if HP <= 30 %: Potion.
- **Reset** if no Spearow yet.

## 8. Cerulean, Misty

- Skip Swimmer Luis.
- Skip Picnicker Diana.
- **Leader Misty** (you Lv 19). Before: if HP <= 50 %: Potion. In battle, first: if HP <= 50 %: Potion.
  - Staryu Lv 18 [slower; Water Pulse <= 9, crit 18]: if Lv >= 19: Mega Kick (2 hits, 75 % acc); else Water Gun (6 hits; 4 hits in Torrent)
  - Starmie Lv 21 [slower; Swift <= 16, crit 32]: if Lv >= 19: Bite (3 hits); else Mega Kick (4 hits, 75 % acc)
- **Reset** if timer >= 36:40.

## 9. Rival 2, Nugget Bridge and Bill

The Cerulean rival is a coord-event fight north of the city. Route 24's five bridge trainers and the Rocket's coord-event fight are forced. Bill gives the S.S. Ticket.

- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 10. Dig grunt, S.S. Anne, Bicycle and Rock Tunnel

The Dig grunt gives TM28. Vermilion: the Fan Club chairman's Bike Voucher, the S.S. Anne rival and the captain's HM01. Back to Cerulean for the Bicycle, then Route 9 and Rock Tunnel.

- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - Cerulean Rocket beaten: TM28 x1 (picked up, not taught: no_dig)
  - hidden Rare Candy at Route6 (19, 5): 34 extra tiles, picked up
  - trade Farfetchd: obtained (6 species owned)
  - bought 5 Super Potion for $3500
  - taught HM01 to Farfetchd
  - bought 5 Repel for $1750
  - bought 3 Super Potion for $2100
  - hidden Rare Candy at Route9 (63, 2): 0 extra tiles, picked up
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 11. Lavender, Celadon and the Rocket Hideout

Celadon: the Dept. Store, the Tea. Rocket Hideout: the Lift Key grunt, Giovanni and the Silph Scope.

- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - sold Nugget
  - sold the Nugget for $5000
  - bought 2 X Speed for $700
  - bought 8 X Special for $2800
  - gift Eevee: obtained (7 species owned)
  - Rare Candy on the carry: Lv31 -> Lv32
  - Rare Candy on the carry: Lv32 -> Lv33
  - Rare Candy on the carry: Lv33 -> Lv34
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 12. HM02, Surge, Pokémon Tower and Snorlax

HM02 Fly from the Route 16 house. Lt. Surge. Tower: the rival on 2F, the Marowak ghost, Mr. Fuji's Poké Flute. Snorlax is a Lv 30 static: a wild battle the encounter rules may answer.

- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - got HM02 (Fly) in the Route 16 house
  - Pidgey forgets Sand Attack for HM02
  - taught HM02 to Pidgey
  - bought 15 Great Ball for $9000
  - bought 2 Antidote for $200
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 13. Cycling Road, Safari Zone, Warden and Koga

The Warden takes the Gold Teeth for HM04. Koga.

- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - Safari: Gold Teeth true, HM03 true
  - Warden: HM04 true
  - Blastoise forgets Water Gun for HM03
  - taught HM03 to Blastoise
  - bought 6 Great Ball for $3600
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 14. Surf, Power Plant, Mansion and Blaine

Power Plant and Cinnabar by Surf; the Mansion's Secret Key opens the gym. Blaine.

- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - Mansion B1F: TM14 Blizzard
  - Mansion B1F: hidden Elixir
  - Mansion B1F: Secret Key
  - bought 28 Great Ball for $16800
  - bought 2 Hyper Potion for $2400
  - deposited Gastly Lv17 in box 1
  - Pikachu -> Raichu: evolved (25 caught)
  - trade Electrode: obtained (27 species owned)
  - Blastoise forgets Mega Kick for TM14
  - taught TM14 to Blastoise
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 15. Sevii Islands 1-3

One Island with Bill; One Island visited is one of Oak's two National Dex conditions. Berry Forest: Lostelle and the Lv 30 Hypno static.

- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 16. Celadon shopping, Silph Co. and Sabrina

Silph Co.: the Card Key, the rival on 7F and Lapras Lv 25, Giovanni 2 and the Master Ball. Sabrina.

- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - bought 1 X Speed for $350
  - bought 9 X Special for $3150
  - bought 1 Guard Spec for $700
  - bought 4 Hyper Potion for $4800
  - Silph 11F: the president's Master Ball
  - gift Lapras: obtained (30 species owned)
  - bought 3 Hyper Potion for $3600
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 17. Erika and Giovanni

Erika, any two of the ring trainers; Giovanni at Viridian.

- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - deposited Electrode Lv24 in box 1
  - Lapras forgets Mist for HM04
  - taught HM04 to Lapras
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 18. Route 22 rival, Victory Road and the Indigo mart

The late Route 22 rival; Victory Road's boulder puzzle is the controller's.

- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - sold Potion
  - sold Super Potion
  - sold TM06 from the TM Case
  - sold TM19 from the TM Case
  - sold TM28 from the TM Case
  - sold TM39 from the TM Case
  - bought 9 Full Restore for $27000
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 19. Elite Four, round 1

Lorelei, Bruno, Agatha, Lance, the Champion. The Hall of Fame save ends round 1.

- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 20. National Dex, Sevii 4-7 and the Rocket Warehouse

- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - bought 15 Great Ball for $9000
  - bought 18 Great Ball for $10800
  - bought 11 Great Ball for $6600
  - gift Magikarp: obtained (54 species owned)
  - deposited Bellsprout Lv13 in box 2
  - trade Nidorino: obtained (55 species owned)
  - Nidorino -> Nidoking: evolved (56 caught)
  - bought 1 Thunder Stone for $2100
  - Eevee -> Jolteon: evolved (57 caught)
  - bought 1 Leaf Stone for $2100
  - deposited Nidoking Lv31 in box 2
  - Exeggcute -> Exeggutor: evolved (58 caught)
  - bought 1 Fire Stone for $2100
  - deposited Exeggutor Lv25 in box 1
  - Vulpix -> Ninetales: evolved (59 caught)
  - bought 1 Leaf Stone for $2100
  - deposited Ninetales Lv30 in box 1
  - Weepinbell -> Victreebel: evolved (60 caught)
  - deposited Victreebel Lv35 in box 1
  - deposited Jolteon Lv25 in box 2
  - bought 4 Escape Rope for $2200
  - Lapras forgets Confuse Ray for HM07
  - taught HM07 to Lapras
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 21. Mewtwo

Mewtwo is a Lv 70 static in Cerulean Cave.

- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - deposited Tentacruel Lv40 in box 2
  - throw 1: Master Ball at Mewtwo Lv70, catch chance 1.00
  - Mewtwo forgets Recover for TM34
  - taught TM34 to Mewtwo
  - Mewtwo forgets Safeguard for TM26
  - taught TM26 to Mewtwo
  - Mewtwo forgets Swift for TM04
  - taught TM04 to Mewtwo
  - sold Big Pearl
  - sold Pearl
  - bought 2 Revive for $3000
  - bought 5 Full Restore for $15000
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 22. Elite Four, round 2

The rematch trainers.

- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).
