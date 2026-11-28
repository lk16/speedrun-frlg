# Main97's Spearow, Route 3 (2026-11-30)

**External evidence.** What Main97 did on video, read frame by frame; the mechanism is cited from the decomp
where the playbook relies on it.

## Sources and method

| run | video | version | run time | sampled |
| --- | --- | --- | --- | --- |
| **WR** 3:25:25 | `frlgr2-wr-3.25.25-main97.mp4` | FireRed | video - 4.8 s (`data/wr-landmarks-misty.json`) | 1112-1124 at 1 s, 1113.4-1118.4 at 0.25 s, 1115.3-1118.0 at 8 frames (one running tile), 1118.5-1148.5 at 2.5 s |
| **S18417** (2026-11-12 stream, Misty 27:07) | `main97-twitch-stream-2026-11-12.mp4` | LeafGreen | video - 8450.3 s | 9524-9572 at 4 s, 9525.2-9530.2 at 0.25 s, 9529.9-9532.6 at 8 frames, 9532.5-9536.5 at 0.2 s, 9562-9568 at 0.3 s, 9568-9628 at 3 s |

`tools/frame-sheet.sh` sheets of the game window, read directly (no subagent; 9 sheets). The sheets stay in the
scratchpad (`pbhunt-*`).

## Where and how

Route 3's grass, from the layout (`decompiled/data/maps/Route3/map.json`, layout `Route3`; the encounter type of
each metatile, `human-run/tools/pathenc.py`): two patches, the **middle** one at x 33-47, y 11-16, directly south
of the path after Bug Catcher James (32, 6), with Lass Robin (40, 11) (`MOVEMENT_TYPE_WANDER_UP_AND_DOWN`, sight 3)
on its top row; and an **east** one at x 71-80, y 10-16, beside the exit to Route 4 (the Mt. Moon Center door is
Route 4 (12, 5)). Both roll the same table (`sRoute3_LeafGreen`, rate 21, Spearow slots 0/2/6 = 35 %, Lv 6-8,
`decompiled/src/data/wild_encounters.json`).

**Both runs hunt the middle patch, right after James**, not the east one beside the Center:

| | WR (FireRed) | S18417 (LeafGreen) |
| --- | --- | --- |
| James's fight over, field back | 1113.65 | about 9527.9 |
| first step into the grass | about 1115.8, the patch's top-left, left of Robin | about 9529.5, the same corner |
| the walk in the grass | down to the bottom row, right along it, up: about 11 grass steps at a run | down, right along the bottom row to the rock edge, up the east edge, a turn at the top: about 15 steps |
| encounter (flash) | 1117.2 (run 18:32.4): **Spearow Lv 6** | 9532.3 (run 18:02.0): Mankey Lv 7 (caught: Bubble, Leer, one ball), field 9564.1; then about 4 steps down the east edge, 9565.9 (run 18:15.6): **Spearow Lv 6** |
| carry at the first menu | Squirtle Lv 15, 13/40 HP (in Torrent: 13 = 40 / 3) | Squirtle Lv 15, 13/40 (in Torrent) |
| catch | Tackle (bar to about 45 %), Peck 13 -> 10, **one Poke Ball: caught** (2 menus), no nickname | Tackle (bar to about 50 %), Peck 13 -> 9, Poke Ball "Almost had it!", Peck 9 -> 6, **second ball: caught** (3 menus) |
| battle | 1117.2-1146 (29 s) | 9565.9-9606 (40 s) |
| afterwards | Route 4 Center 1150-1171: the PC, **no heal** (10/40) | Route 4 Center 9622-9633: the Magikarp, **no heal** (6/40) |

So: one weakening Tackle to about half the bar, then Poke Balls; no Potion; the damage is kept (it holds the HP in
the Torrent window for Mt. Moon, `main97-torrent.md`). Grass steps to the Spearow: about 11 (WR) and about 19, one
Mankey on the way (S18417). Neither run walks Route 3 first: the hunt starts at James's spot, and the patch is beside
the path to the Center (James to the patch about 2 s at a run).

The catch rule matches the playbook's (Tackle while the bar is above 50 %, then balls). Why it works
(`decompiled/src/battle_script_commands.c:9549-9556`, `Cmd_handleballthrow`; Spearow's catch rate 255,
`decompiled/src/data/pokemon/species_info.h:618-627`): odds 255 x (3 max - 2 hp) / (3 max), about 34 % a Poke Ball at
full HP and about 79 % at half (`sim::catch_prob`).

## Not extracted

Other runs' Spearows (the 2026-11-12 attempt 18415, the YouTube streams); the exact tile of each encounter (the
camera follows the player; the counts above are read off the grass rows passing under the sprite, one tile per 8
frames at a run).
