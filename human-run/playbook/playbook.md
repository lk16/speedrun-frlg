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
- End: if poisoned and HP <= 99: Antidote.

## 4. Pewter Gym: Liam and Brock

No Center, no heal in the gym.

- **Camper Liam** (you Lv 11). Before: if poisoned: walk down to 99 HP; if poisoned: Antidote; if HP <= 14: Potion. In battle, first: if HP <= 45 %: Potion.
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

The Warden takes the Gold Teeth for HM04. Base case: Surf on every foe. Shops: the Fuchsia mart stops are the controller's; no playbook override. Koga.

- **Juggler Kirk** (you Lv 41). In battle, first: if HP <= 20 %: Full Restore.
  - Drowzee Lv 31 [faster; Psychic <= 16, crit 33]: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Bite (2 hits)
  - Drowzee Lv 31 [faster; Psychic <= 15, crit 30]: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Bite (2 hits)
  - Kadabra Lv 31 [faster; Future Sight <= 34, crit 69]: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Bite (OHKO)
  - Drowzee Lv 31 [faster; Psychic <= 16, crit 33]: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Bite (2 hits)
- **Juggler Kayden**: Hypno Lv 38: if HP <= 20 %: Full Restore; if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
- **Tamer Edgar**. In battle, first: if HP <= 20 %: Full Restore.
  - Arbok Lv 33: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Sandslash Lv 33: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Arbok Lv 33: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
- **Leader Koga** (you Lv 41). Before: if HP <= 90 %: Hyper Potion; if HP <= 90 %: Super Potion; if HP <= 90 %: Potion; if HP <= 90 %: Full Restore.
  - Koffing Lv 37 [faster; Self Destruct <= 86, crit 172]:
    - if its first turn and HP >= 95 %: X Special
    - if HP <= 20 %: Full Restore
    - if HP <= 50 %: Hyper Potion
    - if HP <= 50 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Muk Lv 39 [faster; Sludge <= 34, crit 69]:
    - if its first turn: X Special
    - if HP <= 20 %: Full Restore
    - if HP <= 27 %: Hyper Potion
    - if HP <= 27 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (3 hits; 2 hits in Torrent)
  - Koffing Lv 37 [faster; Self Destruct <= 86, crit 172]:
    - if its first turn and HP >= 95 %: X Special
    - if HP <= 20 %: Full Restore
    - if HP <= 50 %: Hyper Potion
    - if HP <= 50 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Weezing Lv 43 [faster; Sludge <= 40, crit 81]:
    - if HP <= 20 %: Full Restore
    - if HP <= 50 %: Hyper Potion
    - if HP <= 50 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits)
- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - Safari: Gold Teeth true, HM03 true
  - Warden: HM04 true
  - Blastoise forgets Water Gun for HM03
  - taught HM03 to Blastoise
  - bought 6 Great Ball for $3600
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 14. Surf, Power Plant, Mansion and Blaine

Power Plant and Cinnabar by Surf; the Mansion's Secret Key opens the gym. Blaine. Base case: Surf on every foe. Shops: Cinnabar's one mart stop is the controller's; no playbook override.

- **Leader Blaine** (you Lv 42). Before: if HP <= 90 %: Hyper Potion; if HP <= 90 %: Super Potion; if HP <= 90 %: Potion; if HP <= 90 %: Full Restore. In battle, first: if HP <= 20 %: Full Restore.
  - Growlithe Lv 42 [faster; Take Down <= 27, crit 54]:
    - if HP <= 55 %: Hyper Potion
    - if HP <= 55 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Ponyta Lv 40 [faster; Bounce <= 29, crit 58]:
    - if HP <= 55 %: Hyper Potion
    - if HP <= 55 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Rapidash Lv 42 [slower; Bounce <= 32, crit 64]:
    - if HP <= 55 %: Hyper Potion
    - if HP <= 55 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Arcanine Lv 47 [slower; Take Down <= 50, crit 100]:
    - if HP <= 55 %: Hyper Potion
    - if HP <= 55 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits; OHKO in Torrent)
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

One Island with Bill; One Island visited is one of Oak's two National Dex conditions. Berry Forest: Lostelle and the Lv 30 Hypno static. Base case: Surf on the Three Island bikers and Paxton, Blizzard on Violet's grass line.

- In every battle, first: if HP <= 20 %: Full Restore.
- **Cue Ball Paxton** (you Lv 44). Before: if HP <= 85 %: Hyper Potion; if HP <= 85 %: Super Potion; if HP <= 85 %: Potion; if HP <= 85 %: Full Restore. In battle, first: if HP <= 55 %: Hyper Potion.
  - Weezing Lv 39 [faster; Self Destruct <= 126, crit 252]: if HP <= 55 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf (2 hits; OHKO in Torrent)
  - Muk Lv 39 [faster; Sludge <= 37, crit 75]: if HP <= 55 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf (3 hits; 2 hits in Torrent)
- **Biker Goon**. In battle, first: if HP <= 35 %: Hyper Potion.
  - Koffing Lv 37: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Grimer Lv 37: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
- **Biker Goon 2**: Koffing Lv 38: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
- **Biker Goon 3**: Grimer Lv 38: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
- **Aroma Lady Violet**. In battle, first: if HP <= 35 %: Hyper Potion.
  - Bulbasaur Lv 36: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Blizzard
  - Ivysaur Lv 36: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Blizzard
  - Ivysaur Lv 36: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Blizzard
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 16. Celadon shopping, Silph Co. and Sabrina

Silph Co.: the Card Key, the rival on 7F and Lapras Lv 25, Giovanni 2 and the Master Ball. Sabrina. Base case: bosses by decision tree, Silph grunts Surf. Silph 11F: the president's Master Ball for Mewtwo; the Lapras gift on 7F.

- **Team Rocket Grunt 28** (you Lv 45): Arbok Lv 33 [faster; Bite <= 10, crit 20]: if HP <= 20 %: Full Restore; if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf (OHKO)
- **Rival Silph Bulbasaur** (you Lv 44). Before: if HP <= 90 %: Hyper Potion; if HP <= 90 %: Super Potion; if HP <= 90 %: Potion; if HP <= 90 %: Full Restore.
  - Pidgeot Lv 37 [faster; Wing Attack <= 25, crit 51]:
    - if its first turn: X Special
    - if HP <= 20 %: Full Restore
    - if HP <= 50 %: Hyper Potion
    - if HP <= 50 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits; OHKO in Torrent)
  - Gyarados Lv 38 [faster; Dragon Rage <= 40, crit 40]:
    - if HP <= 20 %: Full Restore
    - if HP <= 50 %: Hyper Potion
    - if HP <= 50 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Blizzard (3 hits, 70 % acc)
  - Growlithe Lv 35 [faster; Take Down <= 21, crit 42]:
    - if HP <= 20 %: Full Restore
    - if HP <= 50 %: Hyper Potion
    - if HP <= 50 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Alakazam Lv 35 [slower; Future Sight <= 48, crit 96]:
    - if HP <= 20 %: Full Restore
    - if HP <= 50 %: Hyper Potion
    - if HP <= 50 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits; OHKO in Torrent)
  - Venusaur Lv 40 [faster; Razor Leaf <= 66, crit 132]:
    - if HP <= 20 %: Full Restore
    - if HP <= 50 %: Hyper Potion
    - if HP <= 50 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Blizzard (2 hits, 70 % acc)
- **Team Rocket Grunt 41** (you Lv 45). In battle, first: if HP <= 20 %: Full Restore.
  - Cubone Lv 32 [faster; Bonemerang <= 24, crit 48]: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf (OHKO)
  - Drowzee Lv 32 [faster; Psychic <= 16, crit 33]: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf (OHKO)
  - Marowak Lv 32 [faster; Bonemerang <= 32, crit 66]: if HP <= 35 %: Hyper Potion; if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf (OHKO)
- **Boss Giovanni 2** (you Lv 46). Before: if HP <= 90 %: Hyper Potion; if HP <= 90 %: Super Potion; if HP <= 90 %: Potion; if HP <= 90 %: Full Restore. In battle, first: if HP <= 20 %: Full Restore.
  - Nidorino Lv 37 [faster; Fury Attack <= 30, crit 60]:
    - if HP <= 35 %: Hyper Potion
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits; OHKO in Torrent)
  - Kangaskhan Lv 35 [faster; Mega Punch <= 37, crit 75]:
    - if HP <= 35 %: Hyper Potion
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits)
  - Rhyhorn Lv 37 [faster; Rock Blast <= 65, crit 135]:
    - if HP <= 35 %: Hyper Potion
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Nidoqueen Lv 41 [faster; Body Slam <= 30, crit 60]:
    - if HP <= 35 %: Hyper Potion
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits; OHKO in Torrent)
- **Leader Sabrina** (you Lv 47). Before: if HP <= 90 %: Hyper Potion; if HP <= 90 %: Super Potion; if HP <= 90 %: Potion; if HP <= 90 %: Full Restore.
  - Kadabra Lv 38 [faster; Future Sight <= 45, crit 90]:
    - if HP <= 20 %: Full Restore
    - if HP <= 35 %: Hyper Potion
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Mr Mime Lv 37 [faster; Psybeam <= 28, crit 57]:
    - if HP <= 20 %: Full Restore
    - if HP <= 35 %: Hyper Potion
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits; OHKO in Torrent)
  - Venomoth Lv 38 [faster; Psybeam <= 17, crit 34]:
    - if HP <= 20 %: Full Restore
    - if HP <= 35 %: Hyper Potion
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits; OHKO in Torrent)
  - Alakazam Lv 43 [slower; Psychic <= 63, crit 126]:
    - if its first turn: X Speed
    - if HP <= 20 %: Full Restore
    - if HP <= 45 %: Hyper Potion
    - if HP <= 45 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits; OHKO in Torrent)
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

- In every battle, first: if HP <= 20 %: Full Restore.
- **Beauty Bridget**. In battle, first: if HP <= 35 %: Hyper Potion.
  - Oddish Lv 21: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Bellsprout Lv 21: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Oddish Lv 21: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Bellsprout Lv 21: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
- **Cooltrainer Mary**. In battle, first: if HP <= 35 %: Hyper Potion.
  - Bellsprout Lv 22: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Bite
  - Oddish Lv 22: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Bite
  - Weepinbell Lv 22: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Bite
  - Gloom Lv 22: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Bite
  - Ivysaur Lv 22: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Bite
- **Leader Erika** (you Lv 48). Before: if HP <= 90 %: Hyper Potion; if HP <= 90 %: Super Potion; if HP <= 90 %: Potion; if HP <= 90 %: Full Restore. In battle, first: if HP <= 35 %: Hyper Potion.
  - Victreebel Lv 29 [faster; Giga Drain <= 36, crit 72]:
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Blizzard (OHKO, 70 % acc)
  - Tangela Lv 24 [faster; Giga Drain <= 26, crit 54]:
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Water Pulse (OHKO)
  - Vileplume Lv 29 [faster; Giga Drain <= 36, crit 72]:
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Blizzard (OHKO, 70 % acc)
- **Cooltrainer Warren**. In battle, first: if HP <= 35 %: Hyper Potion.
  - Marowak Lv 37: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Marowak Lv 37: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Rhyhorn Lv 38: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Nidorina Lv 39: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Nidoqueen Lv 39: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
- **Black Belt Takashi**. In battle, first: if HP <= 35 %: Hyper Potion.
  - Machoke Lv 38: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Machop Lv 38: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
  - Machoke Lv 38: if HP <= 35 %: Super Potion; if poisoned and HP <= 60 %: Full Heal; if poisoned and HP <= 60 %: Antidote; else Surf
- **Leader Giovanni** (you Lv 49). Before: if HP <= 90 %: Hyper Potion; if HP <= 90 %: Super Potion; if HP <= 90 %: Potion; if HP <= 90 %: Full Restore. In battle, first: if HP <= 35 %: Hyper Potion.
  - Rhyhorn Lv 45 [faster; Rock Blast <= 75, crit 150]:
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Dugtrio Lv 42 [slower; Earthquake <= 43, crit 87]:
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Nidoqueen Lv 44 [faster; Earthquake <= 49, crit 99]:
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Nidoking Lv 45 [faster; Earthquake <= 58, crit 117]:
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Rhyhorn Lv 50 [faster; Rock Blast <= 90, crit 180]:
    - if HP <= 35 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
- On the way:
  - As played in ext-A-post-s83 (the controller, seed-specific):
  - deposited Electrode Lv24 in box 1
  - Lapras forgets Mist for HM04
  - taught HM04 to Lapras
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 18. Route 22 rival, Victory Road and the Indigo mart

The late Route 22 rival; Victory Road's boulder puzzle is the controller's. Base case: Victory Road has no trainer rules. Shops: Indigo Plateau mart is workstream E's; not overridden here.

- **Rival Route22 Late Bulbasaur** (you Lv 50). Before: if HP <= 90 %: Hyper Potion; if HP <= 90 %: Super Potion; if HP <= 90 %: Potion; if HP <= 90 %: Full Restore.
  - Pidgeot Lv 47 [slower; Wing Attack <= 36, crit 72]:
    - if its first turn: X Special
    - if HP <= 20 %: Full Restore
    - if HP <= 55 %: Hyper Potion
    - if HP <= 55 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits)
  - Rhyhorn Lv 45 [faster; Rock Blast <= 80, crit 165]:
    - if HP <= 20 %: Full Restore
    - if HP <= 55 %: Hyper Potion
    - if HP <= 55 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Gyarados Lv 45 [faster; Hydro Pump <= 23, crit 46]:
    - if HP <= 20 %: Full Restore
    - if HP <= 55 %: Hyper Potion
    - if HP <= 55 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Blizzard (3 hits, 70 % acc)
  - Growlithe Lv 45 [faster; Take Down <= 30, crit 60]:
    - if HP <= 20 %: Full Restore
    - if HP <= 55 %: Hyper Potion
    - if HP <= 55 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (OHKO)
  - Alakazam Lv 47 [slower; Psychic <= 78, crit 156]:
    - if HP <= 20 %: Full Restore
    - if HP <= 55 %: Hyper Potion
    - if HP <= 55 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Surf (2 hits)
  - Venusaur Lv 53 [slower; Razor Leaf <= 102, crit 204]:
    - if HP <= 20 %: Full Restore
    - if HP <= 55 %: Hyper Potion
    - if HP <= 55 %: Super Potion
    - if poisoned and HP <= 60 %: Full Heal
    - if poisoned and HP <= 60 %: Antidote
    - else: Blizzard (3 hits, 70 % acc)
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

- **Elite Four Lorelei** (you Lv 52). Before: if not none and not (HP <= 70 %): Full Heal; if not none: Full Restore; if HP <= 70 %: Hyper Potion; if HP <= 70 %: Max Potion; if HP <= 70 %: Full Restore. In battle, first: if Lv >= 40 and sleep: Awakening.
  - Dewgong Lv 52 [faster; Ice Beam <= 30, crit 60]:
    - if Lv >= 40 and freeze and not (HP <= 30 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 30 %: Hyper Potion
    - if Lv >= 40 and HP <= 30 %: Max Potion
    - if Lv >= 40 and HP <= 30 %: Full Restore
    - if Lv >= 40 and SpA stage <= +2 and 9+ X Special and HP >= 50 %: X Special
    - if not (Bite PP <= 0): Bite (8 hits)
    - else: Surf (7 hits; 5 hits in Torrent)
  - Cloyster Lv 51 [faster; Dive <= 19, crit 39]:
    - if Lv >= 40 and freeze and not (HP <= 30 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 30 %: Hyper Potion
    - if Lv >= 40 and HP <= 30 %: Max Potion
    - if Lv >= 40 and HP <= 30 %: Full Restore
    - if not (Bite PP <= 0): Bite (4 hits)
    - else: Surf (3 hits; 2 hits in Torrent)
  - Slowbro Lv 52 [faster; Surf <= 39, crit 78]:
    - if Lv >= 40 and freeze and not (HP <= 30 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 30 %: Hyper Potion
    - if Lv >= 40 and HP <= 30 %: Max Potion
    - if Lv >= 40 and HP <= 30 %: Full Restore
    - if not (Bite PP <= 0): Bite (4 hits)
    - else: Surf (6 hits; 4 hits in Torrent)
  - Jynx Lv 54 [slower; Ice Punch <= 38, crit 76]:
    - if Lv >= 40 and freeze and not (HP <= 30 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 30 %: Hyper Potion
    - if Lv >= 40 and HP <= 30 %: Max Potion
    - if Lv >= 40 and HP <= 30 %: Full Restore
    - if not (Surf PP <= 0): Surf (4 hits; 3 hits in Torrent)
    - else: Bite (4 hits)
  - Lapras Lv 54 [faster; Body Slam <= 46, crit 92]:
    - if Lv >= 40 and freeze and not (HP <= 30 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 30 %: Hyper Potion
    - if Lv >= 40 and HP <= 30 %: Max Potion
    - if Lv >= 40 and HP <= 30 %: Full Restore
    - else: Bite (10 hits)
- **Elite Four Bruno** (you Lv 53). Before: if not none and not (HP <= 70 %): Full Heal; if not none: Full Restore; if HP <= 70 %: Hyper Potion; if HP <= 70 %: Max Potion; if HP <= 70 %: Full Restore.
  - Onix Lv 51 [faster; Earthquake <= 45, crit 90]:
    - if Lv >= 40 and its bar <= 50 % and its bar > 30 % and HP >= 30 % and not (Water Pulse PP <= 0): Water Pulse (OHKO)
    - if Lv >= 40 and sleep: Awakening
    - if Lv >= 40 and sleep and not (HP <= 40 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 40 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 40 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 40 %: Hyper Potion
    - if Lv >= 40 and HP <= 40 %: Max Potion
    - if Lv >= 40 and HP <= 40 %: Full Restore
    - if Lv >= 40 and SpA stage <= +1 and 7+ X Special and HP >= 50 %: X Special
    - if Lv >= 40 and Spe stage <= +0 and 3+ X Speed and HP >= 50 %: X Speed
    - if not (Water Pulse PP <= 0): Water Pulse (OHKO)
    - if not (Surf PP <= 0): Surf (OHKO)
    - else: Bite (3 hits)
  - Hitmonchan Lv 53 [faster if Spe >= 102; Sky Uppercut <= 79, crit 159]:
    - if Lv >= 40 and its bar <= 50 % and its bar > 30 % and HP >= 30 % and Spe stage >= +1 and not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if Lv >= 40 and sleep: Awakening
    - if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (4 hits; 3 hits in Torrent)
    - else: Bite (12 hits)
  - Hitmonlee Lv 53 [slower; Mega Kick <= 82, crit 164]:
    - if Lv >= 40 and its bar <= 50 % and its bar > 30 % and HP >= 30 % and Spe stage >= +1 and not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if Lv >= 40 and sleep: Awakening
    - if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (4 hits; 3 hits in Torrent)
    - else: Bite (12 hits)
  - Onix Lv 54 [faster; Earthquake <= 49, crit 99]:
    - if Lv >= 40 and its bar <= 50 % and its bar > 30 % and HP >= 30 % and not (Water Pulse PP <= 0): Water Pulse (OHKO)
    - if Lv >= 40 and sleep: Awakening
    - if Lv >= 40 and sleep and not (HP <= 40 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 40 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 40 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 40 %: Hyper Potion
    - if Lv >= 40 and HP <= 40 %: Max Potion
    - if Lv >= 40 and HP <= 40 %: Full Restore
    - if Lv >= 40 and SpA stage <= +1 and 7+ X Special and HP >= 50 %: X Special
    - if Lv >= 40 and Spe stage <= +0 and 3+ X Speed and HP >= 50 %: X Speed
    - if not (Water Pulse PP <= 0): Water Pulse (OHKO)
    - if not (Surf PP <= 0): Surf (OHKO)
    - else: Bite (4 hits)
  - Machamp Lv 56 [faster; Cross Chop <= 109, crit 219]:
    - if Lv >= 40 and its bar <= 50 % and its bar > 30 % and HP >= 30 % and not (Surf PP <= 0): Surf (4 hits; 3 hits in Torrent)
    - if Lv >= 40 and sleep: Awakening
    - if Lv >= 40 and sleep and not (HP <= 65 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 65 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 65 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 65 %: Hyper Potion
    - if Lv >= 40 and HP <= 65 %: Max Potion
    - if Lv >= 40 and HP <= 65 %: Full Restore
    - if not (Surf PP <= 0): Surf (4 hits; 3 hits in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (5 hits; 4 hits in Torrent)
    - else: Bite (16 hits)
- **Elite Four Agatha** (you Lv 54). Before: if not none and not (HP <= 75 %): Full Heal; if not none: Full Restore; if HP <= 75 %: Hyper Potion; if HP <= 75 %: Max Potion; if HP <= 75 %: Full Restore.
  - Gengar Lv 54 [slower; Shadow Punch <= 42, crit 84]:
    - if Lv >= 40 and its bar <= 50 % and its bar > 30 % and HP >= 45 % and Spe stage >= +1 and not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if Lv >= 40 and sleep: Awakening
    - if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and poisoned and HP <= 50 %: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if Lv >= 40 and Spe stage <= +0 and 2+ X Speed and HP >= 50 %: X Speed
    - if Lv >= 40 and SpA stage <= +1 and 6+ X Special and HP >= 50 %: X Special
    - if not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if not (Bite PP <= 0): Bite (3 hits)
    - else: Water Pulse (4 hits; 3 hits in Torrent)
  - Golbat Lv 54 [slower; Air Cutter <= 42, crit 84]:
    - if Lv >= 40 and its bar <= 50 % and its bar > 30 % and HP >= 30 % and Spe stage >= +1 and not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if Lv >= 40 and sleep: Awakening
    - if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and poisoned and HP <= 50 %: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (4 hits; 3 hits in Torrent)
    - else: Bite (5 hits)
  - Haunter Lv 53 [slower; Dream Eater <= 63, crit 126]:
    - if Lv >= 40 and its bar <= 50 % and its bar > 30 % and HP >= 30 % and Spe stage >= +1 and not (Bite PP <= 0): Bite (2 hits)
    - if Lv >= 40 and sleep: Awakening
    - if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and poisoned and HP <= 50 %: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Bite PP <= 0): Bite (2 hits)
    - if not (Surf PP <= 0): Surf (2 hits)
    - else: Water Pulse (3 hits; 2 hits in Torrent)
  - Arbok Lv 56 [slower; Sludge Bomb <= 76, crit 153]:
    - if Lv >= 40 and its bar <= 50 % and its bar > 30 % and HP >= 30 % and Spe stage >= +1 and not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if Lv >= 40 and sleep: Awakening
    - if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and poisoned and HP <= 50 %: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (4 hits; 3 hits in Torrent)
    - else: Bite (6 hits)
  - Gengar Lv 58 [slower; Sludge Bomb <= 60, crit 120]:
    - if Lv >= 40 and its bar <= 50 % and its bar > 30 % and HP >= 45 % and Spe stage >= +1 and not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if Lv >= 40 and sleep: Awakening
    - if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and poisoned and HP <= 50 %: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if Lv >= 40 and Spe stage <= +0 and 2+ X Speed and HP >= 50 %: X Speed
    - if Lv >= 40 and SpA stage <= +1 and 6+ X Special and HP >= 50 %: X Special
    - if not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if not (Bite PP <= 0): Bite (3 hits)
    - else: Water Pulse (4 hits; 3 hits in Torrent)
- **Elite Four Lance** (you Lv 55). Before: if not none and not (HP <= 85 %): Full Heal; if not none: Full Restore; if HP <= 85 %: Hyper Potion; if HP <= 85 %: Max Potion; if HP <= 85 %: Full Restore; if (Blizzard PP <= 3 or Surf PP <= 6): Elixir; if (Blizzard PP <= 2 or Surf PP <= 4): Max Elixir. In battle, first: if Lv >= 40 and sleep: Awakening.
  - Gyarados Lv 56 [slower; Hyper Beam <= 112, crit 224]:
    - if Lv >= 40 and sleep and not (HP <= 55 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 55 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 55 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 55 %: Hyper Potion
    - if Lv >= 40 and HP <= 55 %: Max Potion
    - if Lv >= 40 and HP <= 55 %: Full Restore
    - if Lv >= 40 and SpA stage <= +1 and 4+ X Special and HP >= 55 %: X Special
    - if Lv >= 40 and Acc stage <= +0 and HP >= 55 %: X Accuracy
    - if not (Blizzard PP <= 2): Blizzard (4 hits, 70 % acc)
    - if not (Bite PP <= 0): Bite (7 hits)
    - else: Surf (7 hits; 5 hits in Torrent)
  - Dragonair Lv 54 [faster; Hyper Beam <= 74, crit 148]:
    - if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Blizzard PP <= 1): Blizzard (2 hits, 70 % acc)
    - if not (Bite PP <= 0): Bite (5 hits)
    - else: Surf (4 hits; 3 hits in Torrent)
  - Dragonair Lv 54 [faster; Hyper Beam <= 74, crit 148]:
    - if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Blizzard PP <= 1): Blizzard (2 hits, 70 % acc)
    - if not (Bite PP <= 0): Bite (5 hits)
    - else: Surf (4 hits; 3 hits in Torrent)
  - Aerodactyl Lv 58 [slower; Hyper Beam <= 94, crit 188]:
    - if Lv >= 40 and sleep and not (HP <= 60 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 60 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 60 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 60 %: Hyper Potion
    - if Lv >= 40 and HP <= 60 %: Max Potion
    - if Lv >= 40 and HP <= 60 %: Full Restore
    - if not (Surf PP <= 0): Surf (2 hits; OHKO in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (3 hits; 2 hits in Torrent)
    - else: Bite (7 hits)
  - Dragonite Lv 60 [Hyper Beam <= 137, crit 274]:
    - if Lv >= 40 and sleep and not (HP <= 50 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 50 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 50 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 50 %: Hyper Potion
    - if Lv >= 40 and HP <= 50 %: Max Potion
    - if Lv >= 40 and HP <= 50 %: Full Restore
    - if Lv >= 40 and Blizzard PP <= 0: Elixir
    - if Lv >= 40 and Blizzard PP <= 0: Max Elixir
    - if not (Blizzard PP <= 0): Blizzard (2 hits, 70 % acc)
    - if not (Bite PP <= 0): Bite (10 hits)
    - else: Surf (9 hits; 6 hits in Torrent)
- **Champion First Bulbasaur** (you Lv 56). Before: if not none and not (HP <= 90 %): Full Heal; if not none: Full Restore; if HP <= 90 %: Hyper Potion; if HP <= 90 %: Max Potion; if HP <= 90 %: Full Restore; if (Blizzard PP <= 2 or Surf PP <= 5): Max Elixir; if (Blizzard PP <= 2 or Surf PP <= 5): Elixir. In battle, first: if Lv >= 40 and sleep: Awakening.
  - Pidgeot Lv 59 [slower; Aerial Ace <= 51, crit 102]:
    - if Lv >= 40 and sleep and not (HP <= 35 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 35 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 35 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 35 %: Hyper Potion
    - if Lv >= 40 and HP <= 35 %: Max Potion
    - if Lv >= 40 and HP <= 35 %: Full Restore
    - if Lv >= 40 and its first turn: Guard Spec
    - if Lv >= 40 and Spe stage <= +0 and HP >= 35 %: X Speed
    - if Lv >= 40 and SpA stage <= +1 and HP >= 35 %: X Special
    - if Lv >= 40 and Acc stage <= +1 and HP >= 35 %: X Accuracy
    - if not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (5 hits; 3 hits in Torrent)
    - else: Bite (6 hits)
  - Alakazam Lv 57 [slower; Psychic <= 106, crit 213]:
    - if Lv >= 40 and sleep and not (HP <= 50 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 50 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 50 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 50 %: Hyper Potion
    - if Lv >= 40 and HP <= 50 %: Max Potion
    - if Lv >= 40 and HP <= 50 %: Full Restore
    - if not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (4 hits; 3 hits in Torrent)
    - else: Bite (3 hits)
  - Rhydon Lv 59 [faster; Earthquake <= 126, crit 252]:
    - if Lv >= 40 and sleep and not (HP <= 30 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 30 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 30 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 30 %: Hyper Potion
    - if Lv >= 40 and HP <= 30 %: Max Potion
    - if Lv >= 40 and HP <= 30 %: Full Restore
    - if not (Surf PP <= 0): Surf (OHKO)
    - if not (Water Pulse PP <= 0): Water Pulse (OHKO)
    - else: Bite (6 hits)
  - Gyarados Lv 59 [slower; Thrash <= 66, crit 132]:
    - if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Blizzard PP <= 0): Blizzard (5 hits, 70 % acc)
    - if not (Bite PP <= 0): Bite (9 hits)
    - else: Surf (8 hits; 6 hits in Torrent)
  - Arcanine Lv 61 [slower; Extreme Speed <= 63, crit 126]:
    - if Lv >= 40 and sleep and not (HP <= 40 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 40 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 40 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 40 %: Hyper Potion
    - if Lv >= 40 and HP <= 40 %: Max Potion
    - if Lv >= 40 and HP <= 40 %: Full Restore
    - if not (Surf PP <= 0): Surf (2 hits; OHKO in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (3 hits; 2 hits in Torrent)
    - else: Bite (7 hits)
  - Venusaur Lv 63 [slower; Solar Beam <= 300, crit 600]:
    - if Lv >= 40 and sleep and not (HP <= 50 %): Full Heal
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 50 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 50 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 50 %: Hyper Potion
    - if Lv >= 40 and HP <= 50 %: Max Potion
    - if Lv >= 40 and HP <= 50 %: Full Restore
    - if Lv >= 40 and Blizzard PP <= 0: Elixir
    - if Lv >= 40 and Blizzard PP <= 0: Max Elixir
    - if not (Blizzard PP <= 0): Blizzard (3 hits, 70 % acc)
    - else: Bite (9 hits)
- **Mart**, Indigo Plateau Pokémon Center 1F (indigo mart): buy Full Restore to 5, Max Potion to 14.
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).

## 20. National Dex, Sevii 4-7 and the Rocket Warehouse

- In every battle, first: if Lv >= 40 and sleep: Awakening.
- **Team Rocket Admin** (you Lv 59). Before: if not none and not (HP <= 80 %): Full Heal; if not none: Full Restore; if HP <= 80 %: Hyper Potion; if HP <= 80 %: Max Potion; if HP <= 80 %: Full Restore. In battle, first: if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal.
  - Muk Lv 52 [faster; Sludge Bomb <= 60, crit 120]:
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Surf PP <= 0): Surf (3 hits; 2 hits in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (4 hits; 3 hits in Torrent)
    - else: Bite (6 hits)
  - Arbok Lv 53 [faster; Sludge Bomb <= 60, crit 120]:
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Surf PP <= 0): Surf (2 hits)
    - if not (Water Pulse PP <= 0): Water Pulse (3 hits; 2 hits in Torrent)
    - else: Bite (4 hits)
  - Vileplume Lv 54 [faster; Giga Drain <= 84, crit 168]:
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Blizzard PP <= 0): Blizzard (2 hits, 70 % acc)
    - if not (Surf PP <= 0): Surf (5 hits; 3 hits in Torrent)
    - else: Bite (5 hits)
- **Team Rocket Admin 2** (you Lv 59). In battle, first: if Lv >= 40 and sleep and not (HP <= 45 %): Full Heal.
  - Golbat Lv 53 [faster if Spe >= 114; Sludge Bomb <= 58, crit 117]:
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Blizzard PP <= 1): Blizzard (2 hits, 70 % acc)
    - if not (Surf PP <= 0): Surf (2 hits)
    - if not (Water Pulse PP <= 0): Water Pulse (3 hits; 2 hits in Torrent)
    - else: Bite (5 hits)
  - Weezing Lv 54 [faster; Explosion <= 238, crit 476]:
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Surf PP <= 0): Surf (2 hits)
    - if not (Water Pulse PP <= 0): Water Pulse (3 hits; 2 hits in Torrent)
    - else: Bite (5 hits)
  - Houndoom Lv 55 [slower; Crunch <= 72, crit 144]:
    - if Lv >= 40 and sleep: Full Restore
    - if Lv >= 40 and paralysis and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and paralysis: Full Restore
    - if Lv >= 40 and freeze and not (HP <= 45 %): Full Heal
    - if Lv >= 40 and freeze: Full Restore
    - if Lv >= 40 and HP <= 45 %: Hyper Potion
    - if Lv >= 40 and HP <= 45 %: Max Potion
    - if Lv >= 40 and HP <= 45 %: Full Restore
    - if not (Surf PP <= 0): Surf (2 hits; OHKO in Torrent)
    - if not (Water Pulse PP <= 0): Water Pulse (2 hits)
    - else: Bite (10 hits)
- Five Island Center: go.
- **Mart**, Four Island Mart (icefall): sell every Tm38; then buy Escape Rope to 4, Full Heal to 2, Max Potion to 4.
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

- **Mart**, Indigo Plateau Pokémon Center 1F (league2 entry): sell every Tm38; then buy Revive to 2, Full Heal to 2, Full Restore to 2, Max Potion to 12.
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

The rematch trainers. Workstream E: Mewtwo leads every rematch room.

- **Elite Four Lorelei 2**. Before: if not none and not (HP <= 75 %): Full Heal; if not none: Full Restore; if HP <= 75 %: Hyper Potion; if HP <= 75 %: Max Potion; if HP <= 75 %: Full Restore.
  - Dewgong Lv 64:
    - if Lv >= 60 and SpA stage <= +1 and HP >= 60 % and not (Calm Mind PP <= 0): Calm Mind
    - if not (Shock Wave PP <= 0): Shock Wave
    - else: Psychic
  - Cloyster Lv 63: if not (Shock Wave PP <= 0): Shock Wave; else Psychic
  - Piloswine Lv 63: if not (Psychic PP <= 0): Psychic; else Shock Wave
  - Jynx Lv 66: if not (Shock Wave PP <= 0): Shock Wave; else Earthquake
  - Lapras Lv 66: if not (Shock Wave PP <= 0): Shock Wave; else Psychic
- **Elite Four Bruno 2**. Before: if not none and not (HP <= 75 %): Full Heal; if not none: Full Restore; if HP <= 75 %: Hyper Potion; if HP <= 75 %: Max Potion; if HP <= 75 %: Full Restore.
  - Steelix Lv 65:
    - if not (Surf PP <= 0): Surf
    - if not (Earthquake PP <= 0): Earthquake
    - else: Psychic
  - Hitmonchan Lv 65:
    - if not (Psychic PP <= 0): Psychic
    - if not (Surf PP <= 0): Surf
    - else: Shock Wave
  - Hitmonlee Lv 65:
    - if not (Psychic PP <= 0): Psychic
    - if not (Surf PP <= 0): Surf
    - else: Shock Wave
  - Steelix Lv 66:
    - if not (Surf PP <= 0): Surf
    - if not (Earthquake PP <= 0): Earthquake
    - else: Psychic
  - Machamp Lv 68:
    - if not (Psychic PP <= 0): Psychic
    - if not (Surf PP <= 0): Surf
    - else: Shock Wave
- **Elite Four Agatha 2**. Before: if not none and not (HP <= 80 %): Full Heal; if not none: Full Restore; if HP <= 80 %: Hyper Potion; if HP <= 80 %: Max Potion; if HP <= 80 %: Full Restore.
  - Gengar Lv 66: if not (Psychic PP <= 0): Psychic; else Shock Wave
  - Crobat Lv 66: if not (Psychic PP <= 0): Psychic; else Shock Wave
  - Misdreavus Lv 65: if not (Shock Wave PP <= 0): Shock Wave; else Psychic
  - Arbok Lv 68:
    - if not (Earthquake PP <= 0): Earthquake
    - if not (Psychic PP <= 0): Psychic
    - else: Shock Wave
  - Gengar Lv 70: if not (Psychic PP <= 0): Psychic; else Shock Wave
- **Elite Four Lance 2**. Before: if not none and not (HP <= 80 %): Full Heal; if not none: Full Restore; if HP <= 80 %: Hyper Potion; if HP <= 80 %: Max Potion; if HP <= 80 %: Full Restore; if (Psychic PP <= 5 or Shock Wave PP <= 5): Max Elixir; if (Psychic PP <= 5 or Shock Wave PP <= 5): Elixir.
  - Gyarados Lv 68: if not (Shock Wave PP <= 0): Shock Wave; else Psychic
  - Dragonite Lv 66: if not (Psychic PP <= 0): Psychic; else Shock Wave
  - Kingdra Lv 66: if not (Psychic PP <= 0): Psychic; else Shock Wave
  - Aerodactyl Lv 70: if not (Shock Wave PP <= 0): Shock Wave; else Psychic
  - Dragonite Lv 72: if not (Psychic PP <= 0): Psychic; else Shock Wave
- **Champion Rematch Bulbasaur**. Before: if not none and not (HP <= 90 %): Full Heal; if not none: Full Restore; if HP <= 90 %: Hyper Potion; if HP <= 90 %: Max Potion; if HP <= 90 %: Full Restore; if (Psychic PP <= 3 or Shock Wave PP <= 3): Max Elixir; if (Psychic PP <= 3 or Shock Wave PP <= 3): Elixir.
  - Heracross Lv 72: if not (Psychic PP <= 0): Psychic; else Shock Wave
  - Alakazam Lv 73: if not (Earthquake PP <= 0): Earthquake; else Shock Wave
  - Tyranitar Lv 72: if not (Earthquake PP <= 0): Earthquake; else Shock Wave
  - Gyarados Lv 73: if not (Shock Wave PP <= 0): Shock Wave; else Psychic
  - Arcanine Lv 73:
    - if SpA stage >= +2: Psychic
    - if not (Earthquake PP <= 0): Earthquake
    - if not (Psychic PP <= 0): Psychic
    - else: Shock Wave
  - Venusaur Lv 75: if not (Psychic PP <= 0): Psychic; else Shock Wave
- Bruno 2 Blastoise Lead: go.
- Trainers and wild Pokémon without a line here: as the controller plays them (not yet written down).
