# Main97's route from Misty to the second Hall of Fame (reference for the playbook extension)

Compiled 2026-11-28 for `playbook/EXTEND.md`. Built only from committed material: `video-analysis/`, `plans/2013-death-resets.md`,
`NEXT.md` OLD APPROACH, `journal/`, and `decompiled/` for the game facts. **Main97 claims are external evidence** (what he did, read off
overlays at 1-60 s sampling); game facts cite `decompiled/`. Anything not in a source is written `unknown`. A line marked (L) is low confidence.

## 0. Source keys and caveats

| key | path (under `human-run/` unless absolute) |
| --- | --- |
| WR | `video-analysis/wr-3.25.25-main97.md` (3:25:25.3 FireRed WR, 2026-08-18; splits are hard data, scene log is 60 s sampling) |
| S12 | `video-analysis/stream-2026-11-12-main97.md` (Twitch stream; "LG PB" 3:27:20 splits; deep run reset at the door) |
| S14 | `video-analysis/stream-2026-11-14-main97.md` (finished LeafGreen run **A1, 3:26:30.9**; 30 s scene pass; sections 2, 3, 5 cited) |
| STR | `video-analysis/STRATEGY.md` (consolidation; section number after the key) |
| T03..T12 | `video-analysis/transcripts/2026-11-DD-*.md` (his speech, whisper), via STR or `transcripts/2026-11-14-youtube.md` (T14) |
| FT | `video-analysis/data/wr-fight-timing.json` (every WR trainer fight, video seconds, to the Route 22 rival) |
| FF | `video-analysis/data/wr-frame-facts.json` + `journal/2026-11-22-10-00-frame-facts.md` (WR X-item counts, HP, levels) |
| LW1 / LW2 | `video-analysis/data/calib/league-wr-r1.md` / `league-wr-r2.md` (WR League per turn) |
| LS1 / LS2 | `video-analysis/data/calib/league-s14-r1.md` / `league-s14-r2.md` (A1 League per turn) |
| V1 / V2 | `video-analysis/data/calib/v1-early-fights.md` / `v2-mid-fights.md` (WR Brock, Misty, S.S. Anne; Koga..Route 22) |
| MA / MB | `video-analysis/data/calib/mid-s14-a.md` / `mid-s14-b.md` (A1 Misty, S.S. Anne, Koga, Blaine; Sabrina, Giovanni 3, rivals) |
| JWF | `journal/2026-11-22-19-30-wr-faithful.md` (WR trainer list by window, WR levels, Safari/Power Plant) |
| JRW | `journal/2026-11-22-17-30-route-windows.md` (WR vs controller route differences) |
| FA | `video-analysis/data/calib/fill-audit.md` (WR dex entries by block) |
| JDX | `journal/2026-11-14-00-30-dex-economy.md` (decomp facts on stones, candies, trades) |
| P2013 | `plans/2013-death-resets.md` (`plans/CURRENT`; the controller's plan, **not** Main97 evidence) |
| D | `/home/luuk/projects/speedrun-frlg/decompiled/` (the repo's `decompiled/`; not mounted inside a worktree) |

- **Two Main97 runs are described.** WR = FireRed, 3:25:25, "FR route". A1 = LeafGreen, 3:26:30.9, the newer "deferred-catch" route (S14, STR 3.3).
  The playbook is LeafGreen (P2013 `version` "LG"), so A1 is the closer reference; WR is the better documented. Where they differ both are listed.
- **Clock.** WR splits are run time. WR per-fight times below are *video* seconds; run = video - 4.8 s (`video-analysis/data/wr-landmarks-misty.json`;
  `wr-3.25.25-main97.md` "Landmarks to Misty"). Several older files say "-35 s": superseded (checked: LW1 Lorelei ends video 2:39:04, split 2:38:58).
  A1 times: run = video + 4:08 (S14). Splits are pressed at the battle-end fade (WR landmarks).
- Dex pairs in split tables are his tracker's counts. WR file: (Bounty-route, PB/WR-route); S12: (WR-route, LG-route). They disagree by 1-2 at some splits (L).
- The player Pokemon is a Squirtle line mon nicknamed "A" (carry) in both runs; all other party members are catches, fodder, carriers (S14 3).
  The rival is therefore the Bulbasaur rival (`TRAINER_RIVAL_*_BULBASAUR`; FT tids 333, 427, 430, 433, 436).

## 1. Splits (his own names; seg = since previous split)

| split | WR 3:25:25 | seg | S12 "LG PB" 3:27:20 | A1 3:26:30.9 | A1 seg | dex WR pair / A1 | WR carry Lv (JWF) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Brock | 14:40 | 14:40 | 14:23 | 14:08 | 14:08 | (3,3) / 3 | 13 |
| Misty | 28:01 | 13:21 | 27:43 | 27:31 | 13:23 | (8,8) / 7 | 21 |
| Bill | 38:10 | 10:09 | 37:49 | not split (A1) | | | 25 |
| Bike | 46:14 | 8:04 | 45:44 | 45:46 (incl. Bill) | 18:15 | (9) / 8 | 27 |
| Rock Tunnel | 55:39 | 9:25 | 55:02 | 55:20 | 9:34 | / 8 | 31 |
| Giovanni 1 | 1:04:56 | 9:17 | 1:04:09 | 1:04:31 | 9:11 | (11) / 10 | 36 |
| Snorlax | 1:19:47 | 14:51 | 1:19:24 | 1:19:22 | 14:51 | (14,15) / 13 | 39 at Surge |
| Koga | 1:31:42 | 11:55 | 1:28:15 | 1:27:49 | 8:27 | (19,20) / 16 | 40 -> 41 |
| Blaine | 1:42:54 | 11:12 | 1:36:19 | 1:35:28 | 7:39 | (27,29) / 20 | 42 |
| Sevii | 1:58:07 | 15:13 | 1:50:42 | 1:50:17 | 14:49 | (35,36) / 27 | 43 |
| Sabrina | 2:11:54 | 13:47 | 2:01:29 | 2:03:28 | 13:11 | (45,46) / 34 | 46 |
| Erika | 2:14:50 | 2:56 | 2:06:02 | 2:07:50 | 4:22 | (46,46) / 35 | 47 |
| Giovanni 3 | 2:23:53 | 9:03 | 2:22:15 | 2:22:57 | 15:07 | (52,51) / 48 | 49 |
| Start E4R1 | 2:36:05 | 12:12 | 2:37:40 | 2:37:45 | 14:48 | (60,60) / 60 (run 2:35:38) | 50 |
| Lorelei..Champ 1 | 2:38:58 / 2:41:03 / 2:42:53 / 2:45:39 / 2:48:50 | | | 2:40:18 / 2:42:32 / 2:44:26 / 2:46:49 / 2:50:12 | | | |
| Icefall Cave | 2:58:24 | 9:34 | | 2:59:37 | 9:25 | | |
| Rocket Warehouse | 3:07:48 | 9:24 | | 3:08:29 | 8:52 | | |
| Lorelei 2..Champ 2 | 3:13:59 / 3:16:03 / 3:17:56 / 3:20:30 / 3:24:12 | | | 3:14:48 / 3:16:41 / 3:18:34 / 3:21:09 / 3:25:16 | | | |
| End (second HoF) | 3:25:25.3 | 1:13 | 3:27:20 | 3:26:30.9 | 1:15 | | |

Sources: WR table (WR), S12 table, S14 section 2, levels JWF "Levels". The WR has **no Surge split** (Surge is inside the Snorlax split, section 4). Post-door
yardstick: Start E4R1 -> End = 49:20 (WR), 48:46 (A1) (S14 2b). Pace rules: section 14.

## 2. Order of places (Misty to the credits)

WR order (FR, run time from FT/WR scene log; video minutes in WR "Appendix") and A1 deviations (S14 3). The controller's own stage order differs in 3 places (JRW; `EXTEND.md` 3).

| # | WR (FireRed) | A1 (LeafGreen) differences |
| --- | --- | --- |
| 1 | Misty, TM03 Water Pulse outside gym; Cerulean rival; Nugget Bridge + Route 24/25 trainers; Bill | same; Bill not split |
| 2 | Cerulean Rocket grunt (house, after Bill), S.S. Anne rival, HM01 Cut, Bike from Vermilion, Route 6 Jeff | Route 6 trainer (Bellsprout 18); Rare Candy found on the route east; Underground Path |
| 3 | Rock Tunnel (Flash), Route 8 Gamer Rich, Celadon: Game Corner, Rocket Hideout, Giovanni 1; Clefairy bought; Dept Store | Route 10 PC deposit; Hideout Blastoise Lv36 at Giovanni; Mansion Eevee room walked |
| 4 | Cut tree, Pokemon Tower (rival, channelers, Marowak, grunts, Fuji, Flute), Vermilion: trash cans, Surge, wake Snorlax (Cycling Road after) | same: Surge before Snorlax (S14 3.10) |
| 5 | **Safari Zone before Koga** (~6 min, North + West), Juggler Kirk, Koga | Safari then Fuchsia gym; second short Safari visit later for Venonat |
| 6 | **Power Plant** (Surf Route 21), Mansion, Blaine | Cinnabar first (one shop, Mansion catches, Blaine); **Power Plant after Erika** with Ponyta lead |
| 7 | Sevii trip 1: Tri-Pass, One Island, Berry Forest, Lostelle; Omanyte revived | same (Celio, Berry Forest, Hypno, Net Ball Venomoth) |
| 8 | Silph: rival, grunt, Giovanni 2, Master Ball; Sabrina; Erika; Warden (Gold Teeth -> Strength) | same order; Erika then Power Plant, Warden, 2nd Safari, Cinnabar lab trades/stones |
| 9 | Viridian gym (Takashi, Warren, Giovanni 3), Route 22 rival, Victory Road (no trainers), Indigo: evolutions and PC shuffle | fill block Slowpoke/Mankey/Fearow/Sandslash, VR catches, Rare Candies, evolutions; 60 at 2:35:38 |
| 10 | E4 R1 -> HoF 1 -> One Island, Mt. Ember (Ruby), Icefall, Dotted Hole, Rocket Warehouse, Cerulean Cave (Mewtwo), E4 R2 | same; Mewtwo caught ~3:08:30 video; no dex step after HoF 1 |

## 3. Misty to Bike (Cerulean, Nugget Bridge, Bill, S.S. Anne)

**Trainers the WR fought** (FT, video s; parties from `D src/data/trainers.h` + `src/data/trainer_parties.h`, verified against the run's reads):

| trainer (FT tid) | party (decomp) | WR t0 / dur s | Main97 moves, if recorded |
| --- | --- | --- | --- |
| Misty (415) | Staryu 18 [Tackle/Harden/Recover/Water Pulse], Starmie 21 [Swift/Recover/Rapid Spin/Water Pulse] | 1627 / 59 | WR: Bite on Staryu, Tackle on Starmie, ~6-7 turns (V1). A1: Bite, Bite(confused), Potion, Bite; Bite, Bite, Potion, Tackle; Persim skipped, potions 5 -> 1 (MA) |
| Rival Cerulean (333) | Pidgeotto 17, Abra 16, Rattata 15, Bulbasaur 18 [Sleep Powder/Poison Powder/Vine Whip/Leech Seed] | 1738 / 83 | unknown (WR); A1 2/60 HP at the end (S14 4) |
| Cale, Ali, Timmy, Reli, Ethan | Caterpie/Weedle/Metapod/Kakuna 10; Pidgey/Oddish/Bellsprout 12; Sandshrew/Ekans 14; Nido M/F 16; Mankey 18 | 1848-2021 | Water Pulse one-shots (WR scene log) |
| Route 24 Rocket grunt (356) | Ekans 15, Zubat 15 | 2053 | unknown |
| Wayne, Kelsey, Flint, Haley | Onix 17; Nido M/F 15; Rattata/Ekans 14; Oddish/Pidgey/Oddish 13 | 2109-2221 | unknown (JWF: the WR's 4 Route 25 trainers) |
| Cerulean Rocket grunt 5 (355) | Machop 17, Drowzee 17 | 2340 | Bite on Drowzee (JRW "Bike") |
| Camper Jeff (146) | Spearow 16, Raticate 16 | 2425 | Route 6, the only Route 6 trainer (JWF) |
| Rival S.S. Anne (427) | Pidgeotto 19, Raticate 16, Kadabra 18, Ivysaur 20 | 2507 / 78 | WR: Bite on all four, 1 crit, ~6 turns (V1). A1: Bite x3 on Pidgeotto; Mega Kick, item (Awakening), Bite on Ivysaur; Water Gun x2 Raticate; Water Pulse Kadabra (MA) |

- Cerulean gym trainer, Surge-gym trainers etc.: not fought by the WR (JWF "no Cerulean gym trainer"). A1: Nugget Bridge group "all fought" (S14 3.5).
- **Teaches**: TM03 Water Pulse from Misty (`D data/maps/CeruleanCity_Gym/scripts.inc`), taught outside the gym (WR 28:32 run). Mega Kick from the Route 4 tutor
  (earlier, `early2.rs` `mega_kick`) is used through S.S. Anne in A1 (S14 3.6). HM01 Cut from the S.S. Anne captain (WR "0:44 HM01 cutscene"; carrier: Farfetch'd, STR 5.2).
  WR move set at Misty/S.S. Anne: Water Pulse, Water Gun, Bite, Mega Kick (V1).
- **Catches / dex**: WR 8 at Misty, 9 at Bike; Spearow (Route 3/4) feeds the Farfetch'd trade (JRW "Misty / Brock"). A1 7 -> 8 (Route 6 Bellsprout fight "dex 7->8", S14 3.6; unclear if a catch (L)).
  Route 5/6 LG tables: `D src/data/wild_encounters.json` ROUTE5 Meowth 35%/Pidgey 40%/Bellsprout 25%.
- **Items**: WR Pewter mart money 4508, Parlyz Heal (WR appendix). A1 bag at Cerulean: Parlyz Heal 3, Awakening 3, Potion 4, Repel 5, Escape Rope 1 (S14 5b); Rare Candy x2 at Misty, Lv20 -> 21 (JWF: two candies in Cerulean, Mt. Moon ball + hidden one, `D data/maps/CeruleanCity/map.json` x18 y7).
  Persim Berry "every run" (STR 6) but A1 skipped it; potions 7 -> 1 as a result.
- **Trades**: Spearow -> Farfetch'd at Vermilion house for Cut (`D src/data/ingame_trades.h`; JDX); Route 5 Nidoran trade is in P2013, **not seen in video: unknown**.
- Splits: Misty 28:01 (WR), 27:31 (A1); Bill 38:10 (WR only); Bike 46:14 / 45:46.

## 4. Rock Tunnel, Celadon, Rocket Hideout, Tower, Surge, Snorlax (Bike to Snorlax split)

| trainer (FT tid) | party (decomp) | WR t0 / dur | Main97 moves / notes |
| --- | --- | --- | --- |
| Rock Tunnel + Route 9/10: Alicia, Conner, Ashton, Winston, Martha, Allen, Lenny, Sofia, Dudley, Dana | Oddish/Bellsprout 18 x4; Caterpie/Weedle/Venonat 20; Cubone/Slowpoke 23; Slowpoke 25; Oddish/Bulbasaur 22; Geodude 25; Geodude/Machop 19 x4; Jigglypuff/Pidgey/Meowth 21; Geodude/Geodude/Graveler 21; Meowth/Oddish/Pidgey 20 | 2810-3296 | 10 fought (JRW); not fought: Jeremy, Heidi, Cooper, Leah, Ariana, Trent. Flash in use; Repel used (S14 3.7) |
| Gamer Rich (264) | Growlithe 24, Vulpix 24 | 3364 | Route 8, just before the split |
| Game Corner grunt 7 | Raticate 20, Zubat 20 | 3524 | |
| Hideout grunts 18, 16, 17 | Koffing/Zubat 21; Sandshrew/Ekans/Sandslash 23; Ekans/Sandshrew/Arbok 23 | 3601-3737 | A1: Sandslash grunt seen |
| Giovanni 1 (348) | Onix 25, Rhyhorn 24, Kangaskhan 29 | 3847 / 53 | Blastoise Lv36 (WR); unknown moves. **Three Rare Candies in the hideout area**: Lv33 -> 35 -> 36 (JWF: Route 9 hidden, Route 6 hidden `D data/maps/Route6/map.json` x19 y5, hideout B3F ball) |
| Rival Tower (430) | Pidgeotto 25, Gyarados 23, Growlithe 22, Kadabra 20, Ivysaur 25 | 4100 / 97 | Lavender; kick first, then Leech Seed/Sand Attack, "lose 30 s" (T06 via STR 4); WR move record unknown |
| Channelers Tammy, Jennifer, Emilia | Haunter 23; Gastly 24; Gastly 24 | 4311-4365 | |
| Tower grunts 19, 20, 21 | Zubat/Zubat/Golbat 25; Koffing/Drowzee 26; Zubat/Rattata/Raticate/Zubat 23 | 4432-4524 | |
| Gentleman Tucker (423) | Pikachu 23 | 4664 | WR only; A1 went cans -> Surge (S14 5a "skipped (inferred)") |
| Lt. Surge (416) | Voltorb 21 [Sonic Boom/Tackle/Screech/Shock Wave], Pikachu 18, Raichu 24 | 4696 / 41 | WR: Blastoise-line carry Lv39; moves unknown. T06: "kick first then special, heal right after to be right outside Torrent" (STR 4) |

- **Surge is fought after the Flute, inside the Snorlax split** (save screen at 1:17 video shows 2 badges, WR appendix; S14 3.10 same). Reason he gives: Torrent from the Lavender rival
  carries into Surge's Voltorb (STR 4). WR Snorlax split is pressed on the Cycling Road at the Max Elixir (JRW "Snorlax / Koga").
- **Celadon**: Game Corner coins ~0:58 video, **Clefairy bought with coins** (~1:05; WR says "180 coins", but `D data/maps/CeladonCity_GameCorner_PrizeRoom/scripts.inc` prices Clefairy 500 (FR) / 750 (LG), Abra 180 / 120:
  the "180" is probably Abra's price or a misread; unknown which). Dept Store ~1:06: Leaf Stone, X Special, X Speed, X Attack, X Accuracy, Guard Spec (WR 2:11 bag). A1: **no shop screen seen** at the Dept Store (S14 3.8).
- **Teaches / HMs**: Flash (HM05 from the Route 2 aide, `D data/maps/Route2_EastBuilding/scripts.inc`) used in Rock Tunnel; Cut on the Celadon tree ~1:07 video; the Eevee gift evolves (A1 1:06:30; stone and species unseen; WR later uses an Eevee Lv25 as ball-thrower).
  Gold Teeth -> Warden -> HM04 Strength comes after Erika (WR 2:15; `D data/maps/FuchsiaCity_WardensHouse/scripts.inc`), see section 9.
- **Catches**: WR dex 9 -> 11 at Giovanni 1; Gastly at the Tower with the traded Farfetch'd as fodder; A1 8 -> 10 -> 13 (Tower Gastly `D` POKEMON_TOWER_3F Gastly 9 slots, L13-19), Marowak (ghost scene) Lv30 (WR 1:13).
  Route 8 Lum Berry grab is part of the LG route (T09/T10 via STR 6); held until Koga, Black Glasses re-equipped after; not confirmed in A1.
- **Moves seen**: Surf not yet; Mega Kick/Bite/Water Pulse/Water Gun. A1 Route 10 PC deposit "make room" (S14 3.7).
- Splits: Rock Tunnel 55:39 / 55:20; Giovanni 1 1:04:56 / 1:04:31; Snorlax 1:19:47 / 1:19:22.

## 5. Safari Zone, Koga (Snorlax to Koga split)

- **Safari first, Koga second (both runs).** WR (FireRed; the LG tables below are the version the playbook plays, so slot percentages differ from what he saw): gate at video 4874, first encounter 4944, out ~5300; 7 species caught in ~7 min at ~30 s per catch; Safari Balls 29 -> 20; dex 14 -> 21 (JWF; JRW;
  WR appendix). WR hunts **North + West** (JWF "Safari and Power Plant"). A1: ~4 min, Nidoran-F (Safari Ball 27 left), Exeggcute, Nidorina, Rhyhorn rock/ball fails, dex 13 -> 16, "left with eight like you're supposed to" (S14 3.11; STR 3.2).
  A9 (abandoned) Safari entrance camp: 12-13 balls, 1 mon (S14 1). **Missed in A1: Rhyhorn, Venonat** (second Safari visit later).
- **Safari LG tables** (`D src/data/wild_encounters.json`; encounter rate 21, `LeafGreen` labels):

| area | land slots |
| --- | --- |
| Center | Rhyhorn 20% L25, Nidoran-F 20% L22, Exeggcute 20% L24-25, Venonat 15% L22, Nidorina 10% L31, Nidorino 5% L31, Parasect 5% L30, Pinsir 4%, Chansey 1% |
| East | Nidoran-F 20% L24, Doduo 20% L26, Exeggcute 20% L23-25, Paras 15%, Nidorina 10% L33, Nidoran-M 5% L24, Parasect 5%, Kangaskhan 4%, Pinsir 1% |
| North | Rhyhorn 20% L26, Nidoran-F 20% L30, Exeggcute 20% L25-27, Paras 15%, Nidorina 10% L30, Nidorino 5% L30, Venomoth 5% L32, Chansey 4%, Tauros 1% |
| West | Doduo 20% L26, Nidoran-F 20% L22, Exeggcute 20% L25-27, Venonat 15% L23, Nidorina 10% L30, Nidoran-M 5% L30, Venomoth 5% L32, Tauros 4%, Kangaskhan 1% |

  His stated rules: stop at ~7 planned catches; Area 3 ("zerg") preferred to the Entrance camp; Rock twice for Venonat/Parasect; Safari Run is instant (STR 5.1; `D src/battle_main.c:4414-4420` per FA).
  HM03 Surf is the Safari secret house gift (`D data/maps/SafariZone_SecretHouse/scripts.inc`); A1 uses Surf by Koga (S14 3.12 "used 1:23:30"; carrier = the Blastoise; which move it replaced: unknown).
- **Koga fights**: Juggler Kirk (decomp Drowzee 31, Drowzee 31, Kadabra 31, Drowzee 31; FT 5353, 56 s; Surf only) then Koga (`D` LEADER_KOGA: Koffing 37, Muk 39, Koffing 37, Weezing 43; FT 5427, 79 s).
  WR: carry Lv40 33/120 enters in the Torrent window; Surf on Muk, Surf on Weezing, Bite at 1 HP; ends 4/123 (V2; FF `1:30:35..1:31:36`). A1: Lv41 33/126, Torrent all fight, **5 Surfs, 0 damage, 0 items** (MA).
  Lum Berry held until Koga on the LG route (STR 6; whether A1 carried it: unknown); no X items or heals in either run. Muk Minimize seen (MA).
- **Items**: Ultra Balls "bought at Fuchsia onwards" (STR 5.4; quantity unknown); Great Balls later. WR bag at 2:11 and X Special counts: section 7.
  A1 "one shop only, in Cinnabar" (section 6), not Fuchsia.
- **Level plan**: WR Lv40 -> 41 at Koga; "double candy" to Lv41-42 after the Juggler added to stop Koga deaths (STR 4, T07/T10).
- Splits: Koga 1:31:42 (WR; Snorlax -> Koga 11:55) / 1:27:49 (A1, 8:27).

## 6. Power Plant, Cinnabar Mansion, Blaine

| item | WR (FR) | A1 (LG) |
| --- | --- | --- |
| order | Power Plant 1:32-1:34 video (Voltorb, Magnemite, Pikachu caught, ~180 s) -> Surf Route 21 -> Mansion -> Blaine | Surf Cinnabar, **one mart**, Mansion, Blaine; **Power Plant later, after Erika** |
| Power Plant catches | 3: Voltorb (video 5634), Magnemite (5674), Pikachu (5774) (JWF); Pikachu caught by an Eevee Lv25 mid-paralysis | Pikachu (dex 36-37), Voltorb Lv25 fought with **Ponyta Lv34 as ball-thrower**; Magnemite seen not caught; "found a Max Potion" (S14 3.17) |
| Mansion | Raticate, Grimer, Ultra Balls; no trainer, quiz; Growlithe (JWF, FR) | Rattata (nickname prompt), **wild Vulpix, Great Ball** (dex 19); no trainer fights |
| Blaine | `D` LEADER_BLAINE: Growlithe 42, Ponyta 40, Rapidash 42, Arcanine 47. WR (FT 6093, 86 s): Surf on Growlithe, Ponyta, Rapidash; Water Pulse then take Fire Blast on Arcanine (carry Lv41 109/123 -> 74/126) (V2) | A1: Lv42 24/129, Torrent, **4 Surfs, 4 OHKOs, 0 damage, 0 items** (MA); quiz handled |
| TMs | TM38 Fire Blast from Blaine (`D data/maps/CinnabarIsland_Gym/scripts.inc`, taught to Mewtwo later); WR Blizzard learn point: unknown (WR moves Surf/Bite/Water Pulse/Blizzard at the League, LW1) | TM14 Blizzard from Mansion B1F (`D data/maps/PokemonMansion_B1F/map.json`); **Water Pulse forgotten, Blizzard learned ~1:37 video** (inferred, S14 3.14; final set Surf/Blizzard/Bite/Water Gun) |
| Items | Moon Stone, Fire Stone in bag at 1:25 (A1 S14 3.13); Cinnabar mart: Elixir, Repel, "scroll to Protein" (A1, srt 1:24:10); Max Repel bought (STR 6) | same A1 |

- **Mansion/Power Plant LG tables** (`D` wild_encounters.json): Power Plant rate 7, Voltorb 30% / Magnemite 30% / Pikachu 25% L22-26 / Magneton 15%;
  Mansion 1F rate 7: Grimer 30%, Raticate 30%, Vulpix 15% L30-32, Rattata 15%, Koffing 5%, Muk 5%; B1F rate 5 adds Ditto 10%.
  His quote "5% early or 25% Power Plant" for Pikachu matches Viridian Forest Pikachu 5% / Power Plant 25% (STR 3.3; forest slot `D` VIRIDIAN_FOREST).
- Fishing from the Cinnabar backyard was proposed as a Power Plant replacement; no timings, not used in A1 (STR 5.3).
- Splits: Blaine 1:42:54 (WR, Koga -> Blaine 11:12) / 1:35:28 (A1, 7:39).

## 7. Sevii trip 1 (Blaine to Sevii split)

- **Forced content** (decomp audit, `journal/2026-11-13-12-30-video-analysis-and-sevii-audit.md`): 4 Three Island biker fights, 2 Bond Bridge trainers, forced Lostelle Hypno Lv30, Lostelle rescue, free Moon Stone (`D data/maps/TwoIsland_JoyfulGameCorner/scripts.inc:164-170`). He also visits the Network Machine / Celio and uses the Tri-Pass (S14 3.14; WR appendix).
- **Trainers fought** (FT 6427-6656; `D`): Biker Goon Koffing 37 + Grimer 37; Goon 2 Koffing 38; Goon 3 Grimer 38; Cue Ball Paxton Weezing 39 + Muk 39; Aroma Lady Violet Bulbasaur 36, Ivysaur 36, Ivysaur 36. Nikki not fought (JWF).
  A1 moves: Metapod led and swapped for Blastoise; unknown otherwise.
- **Catches** (A1, S14 3.14): Ultra Ball Bellsprout 31, Pidgey 32, **Net Ball Venomoth 37**, **Hypno Lv30** (forced static, paralysed, dex 25), Ponyta 34, Diglett Lv16 (Ultra Ball), Weepinbell/Hypno seen (S12). Left without Pidgeotto (35% miss).
  WR (JWF): Ponyta, Pidgey, Gloom, Pidgeotto, Drowzee, Meowth, Golduck catches on the Sevii leg (FR). Bag at 1:41:30: Ultra Ball x18, Great Ball x3. Moon Stone to the Items PC (A1 1:44).
- **LG tables**: Berry Forest rate 21: Pidgeotto 20% L37, Weepinbell 20% L35, Pidgey 10% L32, Bellsprout 10% L30, Venonat 10% L34, Drowzee 10% L34, Exeggcute 5%, Slowpoke 5%, Venomoth 5% L37-40, Hypno 5% L37-40.
  Bond Bridge: Pidgey 30% L29-32, Bellsprout 20% L31, Pidgeotto 15%, Weepinbell 10%, Meowth 10% L31, Venonat 5%, Slowpoke 5%, Persian 5%.
- Other WR events here: One Island Network Machine, Omanyte revived ~1:59 video, Meowth 1:56 (WR appendix).
- Splits: Sevii 1:58:07 (WR, 15:13) / 1:50:17 (A1, 14:49).

## 8. Silph Co, Sabrina, Erika (Sevii to Erika split)

| trainer (FT tid) | party (decomp) | WR t0 / dur | Main97 moves, if recorded |
| --- | --- | --- | --- |
| Rival Silph (433) | Pidgeot 37, Gyarados 38, Growlithe 35, Alakazam 35, Venusaur 40 | 7413 / 113 | A1 (MB): switch in; X Special, X Accuracy(?); Surf Pidgeot, **Blizzard Venusaur**, Bite+Blizzard Gyarados, Bite Growlithe, Surf Alakazam; 9 actions, 86 damage. WR moves unknown |
| Silph grunt (FT tid missing) | read as Cubone/Drowzee/Marowak 32 (JWF); trainer not identified in `D` | 7579 | unknown |
| Giovanni 2 (349) | Nidorino 37, Kangaskhan 35, Rhyhorn 37, Nidoqueen 41 | ~7664 | A1: Lv46 -> 47 31/144 at the end (MB); moves unknown |
| Sabrina (420) | Kadabra 38 [Psybeam/Reflect/Future Sight/Calm Mind], Mr. Mime 37, Venomoth 38, Alakazam 43 [Psychic/Recover/Future Sight/Calm Mind] | 7839 / 79 | WR: enters 43/135; Water Pulse Kadabra, Water Pulse Mr. Mime (she Hyper Potions), X Speed (5 -> 4), Surf Venomoth, Surf Alakazam (V2). A1: swap Metapod -> carry, Surf crit Kadabra, Surf Mr. Mime, Super Potion, X Speed, Surf, Surf; 7 actions, 53 damage; 2/144 at one point (MB; S14 4) |
| Beauty Tamia (266), Lori (267) | Bellsprout 24 x2; Exeggcute 24 | 7972, 8014 | WR fought both (A1 saw 2 Celadon gym trainers) |
| Erika (417) | Victreebel 29 [Stun Spore/Acid/Poison Powder/Giga Drain], Tangela 24, Vileplume 29 | 8044 / 50 | WR moves unknown; STR 4: "Blizzard x2", antidote on the swap turn, X Attack x3 considered; A1 Blastoise Lv48 31/147 at the end (S14 3.16) |

- **Master Ball** from the Silph president (`D data/maps/SilphCo_11F/scripts.inc`) ~2:09 video (WR); used on Mewtwo (section 11). X-item bag at ~2:11 video (WR appendix): Leaf Stone x2, X Attack x3, X Speed x5, **X Special x20**, X Accuracy x3, Guard Spec x2.
  A1 at Indigo: X Attack 3, X Speed 3, X Special 19, X Accuracy 2 (S14 3.22). **Where and how many he bought: unknown** (P2013's `xbuys` buys 8 + 9 X Special at two Celadon stops: that is the model, not him).
- **Evolutions at Silph/Saffron**: WR Weedle -> Kakuna -> Beedrill via Rare Candy (2:05-2:07 video; Kakuna L9 party-select = candy, FA); Caterpie -> Metapod -> Butterfree same window (A1: Weedle->Kakuna 1:52, Kakuna->Beedrill 1:54, Caterpie->Metapod 1:56, Metapod->Butterfree 1:59) (S14 3.15).
  Evolution levels `D src/data/pokemon/evolution.h:9-12` (7 and 10, FA). Also Pikachu -> Raichu (Thunder Stone, WR 2:00), Venonat -> Tangela trade "NORMA" (WR 2:01; `D src/data/ingame_trades.h`, Cinnabar lab lounge), Omanyte revive (WR 1:59), Eevee gift (S14 3.8) and, in P2013 only, the Lapras gift at Silph (not seen in video: unknown).
- Splits: Sabrina 2:11:54 (WR, 13:47) / 2:03:28 (A1); Erika 2:14:50 (WR; "Erika" is pressed at the Warden's door, JRW) / 2:07:50 (A1).

## 9. Warden, stones, Giovanni 3, Route 22 rival, Victory Road, Indigo (Erika to Start E4R1)

| trainer (FT tid) | party (decomp) | WR t0 / dur | Main97 moves |
| --- | --- | --- | --- |
| Black Belt Takashi (324) | Machoke 38, Machop 38, Machoke 38 | 8314 / 63 | A1: single Surf/Water Gun KOs (MB) |
| Cooltrainer Warren (401) | Marowak 37 x2, Rhyhorn 38, Nidorina 39, Nidoqueen 39 | 8415 / 89 | same; WR also fights him (JRW) |
| Giovanni 3 (350) | Rhyhorn 45 [Take Down/Rock Blast/Scary Face/Earthquake], Dugtrio 42, Nidoqueen 44, Nidoking 45, Rhyhorn 50 | 8550 / 87 | WR: carry Lv48 35/143 (Torrent); **Water Pulse** x2 Rhyhorn, Dugtrio, Nidoqueen, Nidoking, Rhyhorn 50 (V2; ends Lv49 39/147). A1: Water Gun, Water Gun, Surf, Surf, Surf, 0 damage, no Torrent (MB). Gives TM26 Earthquake (`D` ViridianCity_Gym) |
| Rival Route 22 (436) | Pidgeot 47, Rhyhorn 45, Gyarados 45, Growlithe 45, Alakazam 47, Venusaur 53 [Razor Leaf/Sweet Scent/Growth/Synthesis] | 8689 / 128 | WR: X Accuracy + X Special (2 items), Surf Pidgeot, **Blizzard Venusaur**, Bite Rhyhorn, Blizzard x2 Gyarados (rain), Bite Growlithe, Surf Alakazam; ~12 turns; Lv49 -> 50 (V2; FF x-queue). A1: 1-2 X Special, Surf Pidgeot, Blizzard Venusaur, Bite Rhyhorn, Bite+Blizzard Gyarados, Bite Growlithe, Surf Alakazam; 9 actions, 64 damage (MB) |

- **Order after Erika** (WR): wild Tangela caught ~2:14 video; Gold Teeth -> Warden (Strength, 2:15); **Nidorino -> Nidoking (Moon Stone), Clefairy -> Clefable (Moon Stone)** 2:16-2:17 (dex 46 -> 50);
  Viridian gym; Route 22 rival 2:25; Victory Road 2:28-2:31 (Psyduck 53 -> 54, boulders); Indigo 2:32-2:35: party shuffle (Persian 32, Growlithe 32, Pidgeotto, Gloom, Exeggcute) and PC deposit; 60/60 at 2:33 video (WR appendix).
  A1 (S14 3.18-3.21): Power Plant (Ponyta lead), Warden Strength (2:07), 2nd Safari **Venonat Great Ball with Ponyta** (2:08:30), Cinnabar lab trades + stones (2:10-2:12: Nido -> Nidorino, Nidoking sprite, Pikachu -> Raichu, Tangela/Electrode trades; dex 39 -> 44 -> 48 in ~60 s),
  Giovanni 3, rival 7, then the **fill block 2:22-2:32**: Slowpoke (dex 50), Mankey Lv34 Ultra Ball, Fearow Lv40 (dex 51-56), Victory Road: Geodude, Sandslash Lv44 -> box 2 (dex 54), Rare Candies on Mankey (-> Primeape, 35) and Geodude (-> 33),
  **Nidorina -> Nidoqueen, Clefairy -> Clefable** (2:32), Exeggcute evolution (2:31:30), **dex 60 at video 2:31:30 (run 2:35:38)**. Clefairy was not candied in A1 ("two other candy mons on the next splits", T14 2:16:03).
- **Late-block variants seen in S12's deep run** (reset at the door with 60/60, run 2:39:37): Power Plant Magnemite by Ponyta, Fighting Dojo Hitmonlee gift, Victreebel by Leaf Stone, Onix caught by a Victreebel, Machop by Nidoqueen with a Great Ball,
  improvised Marowak/Onix/Geodude (self-destruct) after a missed Sevii catch (S12 deep-run section).
- **Victory Road LG tables** (`D` wild_encounters.json): 1F rate 7: Machop 20% L32, Geodude 20% L32, Onix 30% L40-46, Zubat 10%, Sandslash 5% L44, Golbat 5%, Marowak 5% L44-46, Machoke 5%; 2F: Primeape 10% L42, Onix 20% L45-48, Machop/Geodude 20% L34.
  Route 22: Rattata 45%, Mankey 45%, Spearow 10% (L2-5). Route 23: Mankey 30% L32-34, Fearow 25% L40-44, Spearow 15%, Sandshrew 20%, Primeape 5% L42, Sandslash 5% L44. Route 15: Venonat 30% L24-26 (his "forced 30%" Venonat, STR 5.1).
- **Candies/stones by decomp** (JDX): free Rare Candies at Warden's House (`D FuchsiaCity_WardensHouse/map.json:58`), Mt. Moon 1F, Hideout B3F, Tower 6F, Silph 10F, Victory Road 1F; hidden at Cerulean, Routes 6, 9, 12, 17, Mansion 3F, Cape Brink.
  Moon Stone: Mt. Moon, Hideout B2F, Mansion 1F, Two Island; Leaf: Safari East ball + Center hidden; Thunder: Power Plant; Fire/Water bought only (Celadon 4F, 2100). He says: "late moon" (Moon Stones for Nidorino/Nidorina/Clefairy) is a lever (STR 5.2).
- **Indigo mart (A1)**: price list Ultra Ball 1200, Great Ball 600, Full Restore 3000, Max Potion 2500, Revive 1500, Full Heal 600 (his screen); money 4160 after buying; the item bought is not readable; Full Restore x4 in the bag by 3:15:30 (S14 3.22).
- Held items: carry holds **Black Glasses** ("A / BLASTOISE Lv50 BLACKGLASSES", FF 2:35:33; Bite is a special Dark move in gen 3). Lum Berry: Route 8 to Koga on the LG plan (STR 6; not confirmed in A1).
- Splits: Giovanni 3 2:23:53 (WR, 9:03) / 2:22:57 (A1, 15:07); Start E4R1 2:36:05 / 2:37:45. Entry targets: low 2:37 / 2:36 (STR 7).

## 10. Elite Four round 1 and Champion (Start E4R1 to the first Hall of Fame)

The WR/A1 Blastoise "A" fights alone: **Surf / Bite / Water Pulse (WR) or Water Gun (A1) / Blizzard**, Black Glasses, Lv50 entering (WR) or Lv52 after Lorelei (A1 reads), 55 on double candy for Lance (A1).
Parties verified in `D src/data/trainers.h` + `trainer_parties.h` (TRAINER_ELITE_FOUR_*, TRAINER_CHAMPION_FIRST_BULBASAUR).

| fight | party (decomp) | WR actions (LW1; video times 2:36-2:49) | A1 actions (LS1) | X items WR / A1 (FF; LS1) |
| --- | --- | --- | --- | --- |
| Lorelei | Dewgong 52 [Ice Beam/Surf/Hail/Safeguard], Cloyster 51, Slowbro 52, Jynx 54, Lapras 54 | 13: **4 X Special first** (Dewgong, Hail), Bite x2 Dewgong, Bite Cloyster, Bite Slowbro, Surf Jynx, Full Restore, Bite x3 Lapras; 261 damage; Lv50 -> 52 | 11: 4 X Special, Bite x2 Dewgong, Bite Cloyster/Slowbro, Surf Jynx, Bite x2 Lapras; 110 damage, no heal ("never used one on Lorelei") | Special 4 / Special 4 |
| Bruno | Onix 51, Hitmonchan 53, Hitmonlee 53, Onix 54, Machamp 56 | 9: Full Restore, 2 X Special, X Speed, 5 Surf (Onix Earthquakes) | 10: Max Potion, 2 X Special, X Speed, Guard Spec; Surf each | Special 2 + Speed 1 / Special 2 + Speed 1 + Guard Spec 1 |
| Agatha | Gengar 54, Golbat 54, Haunter 53, Arbok 56, Gengar 58 | 7: X Speed, X Special, 5 Surf (Gengar Double Team x2) | 7: X Special, X Speed, Surf x5; Blastoise at 1 HP (Shadow Punch 31) | Special 1 + Speed 1 / same |
| Lance | Gyarados 56, Dragonair 54, Dragonair 54, Aerodactyl 58, Dragonite 60 | ~10: overworld Full Restore; X Accuracy, X Special, Full Restore (Hyper Beam missed), Bite, Bite, Blizzard; Dragonair x2 + Dragonite one Blizzard each; Surf Aerodactyl | 7: X Special, X Accuracy, Blizzard crit KO Gyarados (it Bit twice, 18 each); Blizzard on Dragonair x2 + Dragonite ("double candy -> Blizzard x2", Lv55); Surf crit Aerodactyl | Accuracy 1 + Special 1 / same |
| Champion | Pidgeot 59, Alakazam 57, Rhydon 59, Gyarados 59, Arcanine 61, Venusaur 63 | 13: Guard Spec, X Speed, 3 X Special on Pidgeot, Surf; X Accuracy then **Blizzard crit** Venusaur; Surf Alakazam, Surf Rhydon; Bite + Blizzard Gyarados; Surf Arcanine; 36 damage, overworld Full Restore + Elixir before | 13: Guard Spec, X Speed, 2 X Special, Surf crit Pidgeot; X Special, Blizzard Venusaur; Surf Alakazam/Rhydon; Full Restore, Bite, Blizzard Gyarados; Surf Arcanine; ends 130/175 | Guard 1 + Speed 1 + Special 3 (+ Accuracy 1) |

- **Totals** (WR; FF): X Special 18 -> 7 over the round (11 used: 4+2+1+1+3), X Speed 4 -> 1, X Accuracy 2 -> 0, Guard Spec 2 -> 1, X Attack never used, Full Restore x5 used (start count ~9 inferred, 4 left) (LW1).
  A1: X Special 19 -> 8, X Speed 3 -> 0, Guard Spec 2 -> 0, Full Restore 5 -> 4, plus Max Potion x2 and a Hyper Potion between fights (LS1).
- Carry stats: HP 150/153/156/159/162/165/167 at Lv50-56 (WR); HP 160..175 at Lv52-57 (A1) (LW1; LS1).
- PP: "PP was restored" (Max Elixir/Elixir) between Lance and Champion in A1 (S14 5d); WR one Elixir before the Champion. He "always saves two turns in a heal" (S14 5d).
- Parties' exact moves are in `D`; the Champion's Alakazam/Rhydon never moved in either run.
- Splits: Lorelei 2:38:58 / Bruno 2:41:03 / Agatha 2:42:53 / Lance 2:45:39 / Champion 2:48:50 (WR); A1 2:40:18 / 2:42:32 / 2:44:26 / 2:46:49 / 2:50:12.

## 11. After the first Hall of Fame: Oak, Ember, Icefall, Dotted Hole, Warehouse, Mewtwo

No dex work remains after HoF 1 (the 60 are caught before the League; WR "Start E4R1 (60,60)"). Sequence (WR appendix video times; A1 S14 3.24):

| step | evidence |
| --- | --- |
| soft reset, Oak (both Pokedexes) | A1 2:47:30-2:48 video; National Dex check needs One Island visited and 60 caught (`D data/maps/PalletTown/scripts.inc:50-57`) |
| fly One Island, Celio, Seagallop, Mt. Ember (2 grunts, Strength boulders, Ruby) | WR 2:51-2:55; A1 Ruby 2:52 video -> Celio. Grunts: GRUNT_43 Cubone 37 + Marowak 37, GRUNT_44 Rattata/Raticate/Sandshrew/Sandslash 35 (`D`) |
| Icefall Cave (wild Zubat 38, grunt, Lorelei scene; Escape Ropes) | WR 2:57-2:58 (split 2:58:24); HM07 Waterfall: carrier unknown (the controller teaches Lapras, `journal/2026-11-22-17-00-postgame.md`) |
| Dotted Hole / Ruin Valley, Sapphire scene | WR 3:00; details unknown (the controller: Cut on the braille) |
| Rocket Warehouse (5 Island) | WR 3:01-3:06 (split 3:07:48). A1: grunts Arbok 53 (Lum Berry cures poison), Weezing 54, Magneton 46, admins; Blastoise Lv59 -> 60; chose to "gun the heal range" at Lv58 (T14 2:59:44). `D`: ADMIN Muk 52/Arbok 53/Vileplume 54; ADMIN_2 Golbat 53/Weezing 54/Houndoom 55; Gideon Voltorb/Electrode/Magnemite/Magneton/Porygon 46 |
| Sapphire to Celio -> `FLAG_SYS_CAN_LINK_WITH_RS` (switches the League to the rematch) | `D data/maps/OneIsland_PokemonCenter_1F/scripts.inc:274-277`; `PokemonLeague_LoreleisRoom/scripts.inc:57-62` (EXTEND.md) |
| Max Repel x2 for the cave (A1 bag 3:04:30; Max Repel bought at Cinnabar, STR 6) | S14 3.24 |
| **Cerulean Cave**: wild Kadabra 67 on the way, **Mewtwo Lv70 static** (`D data/maps/CeruleanCave_B1F/scripts.inc:37`) | A1 3:07:30 video, caught by ~3:08:30; "the encounter was like 30 s"; WR caught "unsampled between ~3:08 and 3:12" |

- **Ball**: Master Ball (Silph president, WR 2:09 video; STR 4). Cave encounters: 5 cost ~1:30 even with Repel (T03 via STR 4/8); LG cave table `D` CERULEAN_CAVE_1F rate 7: Magneton 20%, Parasect 25%, Golbat 14%, Primeape 11%, Ditto 11%, Machoke 10% ...; B1F: Kadabra 25% L58-67, Ditto 25%, Parasect 14%, Golbat 11%, Magneton 10%, Machoke 10%.
- **Mewtwo moves** (his words and reads): stats checked "180 attack, 230 special" (T03 4:02:35 via STR 4). WR set: Psychic, Fire Blast, Earthquake, Safeguard (LW2). A1: Psychic, Fire Blast (PP 5), Safeguard, Shock Wave (PP 20); **Earthquake TM replaces Safeguard** before Lance 2 (LS2).
  Natural moves of a Lv70 Mewtwo `D src/data/pokemon/level_up_learnsets.h:2124-2137` include Safeguard (55) and Psychic (66). TM sources: Fire Blast TM38 (Blaine), Earthquake TM26 (Giovanni), Shock Wave TM34 (Surge) (`D data/maps/*Gym/scripts.inc`); **which move each TM replaced, and when taught: unknown** (WR: HM/TM teach to Clefable "ABLE" at 3:11 video is a different mon, purpose unknown).
- Mewtwo HP: 231 / 235 / 238 / 241 at Lv70-73 (WR, FF); 248 / 251 / 254 / 258 (A1, LS2). Held item: not seen. Max Elixir kept for the Mewtwo run (T14 3:13:57).
- Segment splits: Icefall 2:58:24 / 2:59:37, Warehouse 3:07:48 / 3:08:29; Warehouse -> Lorelei 2 = 6:11 / 6:19 (includes the cave and Mewtwo).

## 12. Elite Four round 2 and Champion rematch (Mewtwo "A" alone; Blastoise benched)

Parties `D` (TRAINER_ELITE_FOUR_*_2, TRAINER_CHAMPION_REMATCH_BULBASAUR). Moves: WR LW2 (video 3:12-3:24), A1 LS2.

| fight | party (decomp) | WR (LW2) | A1 (LS2) |
| --- | --- | --- | --- |
| Lorelei 2 | Dewgong 64, Cloyster 63, Piloswine 63, Jynx 66, Lapras 66 | 8 actions: Psychic x2 Dewgong (miss on Double Team), one hit each; Dewgong Surf 63, Lapras Ice Beam crit 155; 218 damage; Hyper Potion afterwards | 7: X Special x2 (Dewgong Double Team), Shock Wave Dewgong, Shock Wave Cloyster, Psychic Piloswine, Fire Blast Jynx, Psychic Lapras; 0 damage |
| Bruno 2 | Steelix 65, Hitmonchan 65, Hitmonlee 65, Steelix 66, Machamp 68 | 5: one hit each (**Fire Blast** on Steelix); 0 damage; Max Elixir after | 6: Fire Blast missed Steelix, Rock Tomb 24; Fire Blast KO; Psychic Hitmonlee/Hitmonchan/Machamp; Lv71 |
| Agatha 2 | Gengar 66, Crobat 66, Misdreavus 65, Arbok 68, Gengar 70 | 6: X Special on Misdreavus, Shadow Ball crit 172; Full Restore after | 6: Shock Wave then Psychic on Misdreavus (to save Psychic PP 2/10), Shadow Ball 87; Full Restore + Max Elixir after |
| Lance 2 | Gyarados 68, Dragonite 66, Kingdra 66, Aerodactyl 70, Dragonite 72 | 7: **Safeguard** vs Gyarados (Dragon Dance, Thunder Wave blocked), X Special (LW2 counts 1; FF counts 2: sources disagree), Psychic; then one Psychic each | 9: Safeguard, X Special x3, Psychic Gyarados; Psychic Kingdra/Dragonite/Aerodactyl/Dragonite |
| Champion 2 | Heracross 72 [Megahorn/Earthquake/Counter/Rock Tomb], Alakazam 73, Tyranitar 72 [Crunch/Earthquake/Thunderbolt/Aerial Ace], Gyarados 73, Arcanine 73, Venusaur 75 | 11: Psychic Heracross; Alakazam: X Special, X Attack x2, Earthquake crit (Shadow Ball 62, 2 Calm Mind); EQ Tyranitar (sandstorm); Psychic x2 Gyarados (Hydro Pump 79); Full Restore, then EQ Arcanine (Extremespeed 63); Psychic Venusaur; ends 148/241; 204 damage | 11: Psychic Heracross; Alakazam: X Attack x3, Full Restore, Earthquake crit (Shadow Ball crit 118, Psychic 73/104/94 taken); EQ Tyranitar; **Shock Wave Gyarados at 28 HP = "46-47% to die" accepted**; Full Restore at 12 HP, EQ Arcanine (Extremespeed 55); Psychic Venusaur; ends 171/258 |

- X items: WR R2 X Special 6 -> 3 (LW2: Agatha 1, Lance 1, Champion Alakazam 1; FF puts 2 in Lance and 0 in Champion 2: unresolved), X Attack 3 -> 1 (Alakazam x2); A1 X Special 8 -> 3 (Lorelei 2, Lance 3), X Attack 3 -> 0 (Alakazam x3), Full Restore 5 -> 2, Max Elixir 1 -> 0 (LW2; LS2; FF x-queue; the two runs' counts differ).
  His rule: "X Special (+1), Guard Spec, then Shock Wave" for Champion 2 Gyarados (T03 4:13:08, garbled); "I didn't have an X Special for Champ 2" is why a strategy failed (STR 4).
- Sandstorm from Tyranitar chips Mewtwo for 1/16 per turn including after replacements (LW2; LS2). Hyper Potion (+200) and Full Restore are the League heals (LW2).
- Splits: Lorelei 2 3:13:59 / 3:14:48; Bruno 3:16:03 / 3:16:41; Agatha 3:17:56 / 3:18:34; Lance 3:20:30 / 3:21:09; Champion 3:24:12 / 3:25:16; End 3:25:25.3 / 3:26:30.9 (HoF screen shows in-game time 3:15, WR appendix). Credits: first black frame after HoF 2 (`D src/hall_of_fame.c:665-697` via `journal/2026-11-22-17-00-postgame.md`).

## 13. Dex: 60 species, how he gets them (both runs; all citations as above)

| block | WR | A1 |
| --- | --- | --- |
| starter + bugs | Squirtle line (3 by Brock: starter + 2) | same; Weedle + Caterpie caught in the forest (S14 3.1) |
| Route 3/4, Mt. Moon | Spearow/Zubat/Rattata/Paras; Spearow reserved for the Farfetch'd trade (JRW); dex 8 at Misty | Spearow, Zubat, Paras; dex 7 |
| Game Corner / Mansion | Clefairy bought (Game Corner), Abra bought (P2013 special; not seen in video: unknown) | not seen |
| Tower / Surge leg | Gastly (Farfetch'd as fodder), Pikachu later | Gastly; dex 13 at Snorlax |
| Safari | 7 (Nido-F/M, Nidorina, Exeggcute, Rhyhorn, Doduo, Venonat per JWF; ~30 s each) | 3 + misses; 2nd visit Venonat |
| Power Plant / Mansion / Route 21 | Voltorb, Magnemite, Pikachu, Raticate, Grimer, Tangela | Pikachu, Voltorb (after Erika); Rattata, Vulpix |
| Sevii | Ponyta, Pidgey, Gloom, Pidgeotto, Drowzee, Meowth, Golduck (JWF, FR) | Bellsprout, Pidgey, Venomoth, Hypno, Ponyta, Diglett |
| gifts / trades / evolutions | Omanyte, Eevee, Lapras, Kakuna/Beedrill, Metapod/Butterfree, Raichu, Tangela, Nidoking, Clefable, **5 evolutions at Indigo** (WR scene 2:32-2:35); **>= 12-14 of 60 are not catches** (FA) | 6 evolutions by 2:32, trades Tangela/Electrode, Mr. Mime (STR 5.2; Hitmonlee Dojo gift in S12 deep run only) |
| end block (Victory Road, Route 22/23, Indigo) | Psyduck (53 -> 54), a second catch, 5 evolutions at Indigo | Slowpoke, Mankey, Fearow, Sandslash, Geodude, candies (section 9) |

- Counts by split: section 1. Ball use: Poke Balls early (1-3), Great/Ultra Balls from Fuchsia, **Net Ball** for Venomoth, Safari Balls 29 -> 20 (STR 5.4; S14).
- Every catch uses the Clemi skip (Help menu on L during the caught jingle, ~2.7 s each) per his own words; legality on this board is a human check (STR 9).
- Which exact four fills the WR's FR-only Psyduck/Growlithe/Gloom need on LG: unknown (JRW "Start E4R1": FR-only species).

## 14. Items bought, money, resets (what exists)

| fact | value | source |
| --- | --- | --- |
| Pewter mart | 1-2 Poke Balls, Parlyz Heal, potions; money 4508 in the WR | WR appendix; STR 6 |
| Cinnabar mart (A1) | Elixir, Repel (Max Repel x4 per T10), Protein ("don't get Protein here" T06); "one shop for everything" | S14 3.13; STR 3.3, 6 |
| Celadon Dept Store / Game Corner | X Special x20, X Speed x5, X Attack x3, X Accuracy x3, Guard Spec x2, Leaf Stone x2 held at ~2:11; "5 sets of coins -> more Full Restores" idea | WR appendix; STR 6 |
| Saffron/Indigo | Indigo: 4160 money after the buy, Full Restore x4 by Lorelei 2; Hyper Potion / Max Potion in A1 League | S14 3.22 |
| Prize money seen | P300 Route 25, P1200 Rock Tunnel, P1400 Brock, P7200 Lance 2 | S14 5b |
| Sells | none observed; TM39 sale in P2013 is the model's | S14 5b |
| Shops with amounts unknown | Celadon X-item spend, Cinnabar spend, Indigo item list | S14 5b "Not extracted" |
| **Reset/pace rules** | E4R1 entry gate: 2:37:45 played out and finished; S12 deep run reset at 2:39:37 with 60/60; "if I enter at 2:38 it is impossible" (T07); WR-possible entry <= ~2:36:39 | S14 6.7; STR 7 |
| Early gates | Brock death rate (75% good day); early-game deaths accepted, no early Revive; "Koga is a hard-ish gate on the FR route" | STR 7 |

## 15. Verification notes (decomp vs the observed run)

- All E4/Champion/gym/rival parties above were read from `D src/data/trainer_parties.h` via `trainers.h` (names via `include/constants/opponents.h`) and match what the overlay reads showed
  (Lance R1 Gyarados 56/Aerodactyl 58, Champion Pidgeot 59/Venusaur 63, Lorelei Dewgong 52/Lapras 54, Sabrina Alakazam 43, Blaine Arcanine 47, Giovanni 3 Rhyhorn 50, Koga Weezing 43).
- Blaine: WR used Water Pulse on Arcanine, A1 Surf x4; trainer parties carry no FireRed/LeafGreen `#ifdef` in `D src/data/trainer_parties.h`, so the parties above hold for both versions (wild tables do differ by version: `_FireRed` / `_LeafGreen` labels).
- **Disagreements between sources** (kept, not resolved): WR "Clefairy 180 coins" vs `PrizeRoom` 500/750; split pairs in WR vs S12 tables; `wr-frame-facts.json` "-0:35" clock (superseded by -4.8 s);
  Surge trainer Tucker fought in the WR (FT) but "cans -> Surge directly" in A1 (S14 5a is an inference from absence).
- **Wrong in the older WR appendix**: "Water Gun learned Lv13 pre-Brock" was corrected (STR 3.2 note); "run starts ~0:00:35 into the file" corrected to 4.8 s (WR "Landmarks to Misty").

## 16. Gaps (segments with no or thin Main97 evidence)

1. **Surge**: party known, his moves per mon unknown (no per-turn read); only "kick first then special" (T06).
2. **Giovanni 1, Tower rival, Erika, Silph Giovanni 2, Silph grunt**: no move record (WR or A1).
3. **Celadon / Cinnabar / Indigo / Saffron shopping**: item lists and quantities unknown (no shop screens); X Special x20 source unknown.
4. **HM/TM teaches**: Surf carrier and replaced move, Strength carrier, Fly carrier, Waterfall carrier, Mewtwo TM order and replaced moves, Mega Kick/Blizzard slots: unknown or inferred.
5. **Icefall, Dotted Hole, Warehouse internals**: only 30-60 s sampling; no per-turn reads of the Warehouse admins (A1 notes enemy species and Lum Berry only).
6. **Fighting Dojo Hitmonlee, Route 1 Pidgey, Cerulean Cave route inside the cave**: mentioned in S12/transcripts only; unclear if on his current route.
7. **Rock Tunnel / Route 25 / Hideout per-fight moves**: Water Pulse one-shots only (WR scene log), no turn data.
8. **Heals between boss fights** in the mid game (Surge to Koga): none seen in WR except the Sabrina Hyper Potion by Sabrina herself; his Potions are "7 -> 1 at Misty" and "no heals outside the League" (J-13 via STR 6).
