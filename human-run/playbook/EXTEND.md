# Extending the playbook from Misty to the credits (work plan, 2026-11-28)

Scope: carry `playbook.json` (now `p7-misty`, power-on to Misty) to the end of the Elite Four Round 2
category: National Dex, the Sevii questline with the Rocket Warehouse, the rematch League, ending at the
second Hall of Fame. **Base case**: sensible, as close to Main97's route as the controller already is,
*not optimised*. `playbook.md` stays generated (`frlg-human playbook-render`, test `md_is_current`). The
finish line is one tier-1 run from power-on to the credits, rendered as a review video.

Every game claim below cites `decompiled/`. Claims about Main97 cite the committed video analysis
(external evidence, not decomp). Everything else is labelled a guess.

## 1. The old full-knowledge controller already plays to the credits

Stage list (`play/legs.rs` `stages()` = `early::stages()` + `early2::stages()` + `legs::rest()`, which
chains `legs2::stages()` and `legs3::stages()`). Each stage ends in a checkpoint and a savestate:

| file | stages, in order |
| --- | --- |
| `early.rs` | power-on, starter, rival-lab, viridian, parcel, deliver, tutorial, forest-north, pewter-gym, brock, pewter-mart, mt-moon-pc |
| `early2.rs` | mt-moon-1f, miguel, mega-kick, cerulean, **misty**, rival-cerulean, nugget-bridge, bill, dig-grunt, bike-voucher, hm01, bike, rock-tunnel, lavender, celadon, xbuy, tea, lift-key, giovanni1-beaten |
| `legs.rs` | giovanni1, hideout-out, hm02-trip, hm02, to-vermilion, surge-cans, surge, fly-lavender, lavender-heal, tower-rival, tower-marowak, fuji-flute, fly-celadon, snorlax, cycling-road, safari-trip, safari-walk, warden, koga |
| `legs2.rs` | teach-surf, power-plant, power-plant-out, to-cinnabar, mansion, cinnabar-dex, blaine, sevii-boat, two-island, three-island, berry-forest, sevii, celadon-shopping, silph-card-key, silph-giovanni, silph-out, sabrina, erika, giovanni, route22, victory-road, indigo-mart, lorelei, bruno, agatha, lance, hall-of-fame (the Champion is inside it) |
| `legs3.rs` | hof1-reset, oak-scene, [dex-fill-NN, dex-finish-N: inserted only while fewer than 60 are caught], dex-finish-party, national-dex, celio-ruby, mt-ember, celio-rainbow, icefall, dotted-hole, warehouse, celio-sapphire, mewtwo, league2-entry, lorelei-2, bruno-2, agatha-2, lance-2, champion-2, hall-of-fame-2 |

Game facts the stage list rests on:
- Oak's National Dex check needs One Island visited and 60 caught (`decompiled/data/maps/PalletTown/scripts.inc:50-57`).
- Celio's Sapphire scene sets `FLAG_SYS_CAN_LINK_WITH_RS` and `FLAG_HIDE_CERULEAN_CAVE_GUARD`
  (`decompiled/data/maps/OneIsland_PokemonCenter_1F/scripts.inc:274-277`). The first flag switches every
  League room to the rematch trainers (`decompiled/data/maps/PokemonLeague_LoreleisRoom/scripts.inc:57-62`,
  `TRAINER_ELITE_FOUR_LORELEI_2`). The second opens Cerulean Cave, where Mewtwo is a Lv 70 static
  (`decompiled/data/maps/CeruleanCave_B1F/scripts.inc:37`).
- The Hall of Fame save ends the first round (`decompiled/src/hall_of_fame.c:428-468`, `legs3.rs` hof1-reset).

CLI (legacy, plan-driven):
`target/release/frlg-human play --plan human-run/plans/1122-lgdescent.md --seed 11 --power-on --until hall-of-fame-2`.
Without `--plan` it uses `plans/CURRENT`, which is `2013-death-resets`.

**Was a full run completed?** Yes, but only on plan `1122-lgdescent`. `runs/human-play/pg-canon5` is one
pure-input log from boot to the second Hall of Fame: frame 1 329 420, 6:10:47 of game time. It was played
in resumed pieces with rollbacks (Lance 2 twice, Champion 2 four times) and a post-HoF dex fill of about
5 400 s (NEXT.md "2026-11-22 23:00 canonical run finished"). Six run directories reach `hall-of-fame-2`,
all on plan 1122 (pg-canon5, pg-dev-fin13, pg-dev-fin19, post-v4-icefall, 1122-lgdescent-s11-v3/v4).
Savestates of every stage are in `$FRLG_ARTIFACTS/states/human-play/1122-lgdescent-s11-v4-final/` (from
koga on) and `.../pg-canon5/` (dex-finish onwards). **Plan `2013-death-resets`, which the playbook uses
as its route skeleton, has never been played past Misty in tier 1.** All 150 playbook runs stop at
`--until misty`; the furthest any plan after 1122 got is agatha (`1952-r3d-cut-route5`).

## 2. What happens today past Misty with `--playbook`

`cli.rs` sets `PbRun.sec` from the next stage (`Engine::section_index_for`). After the last section's
`until` (misty), `stage_done` moves `sec` to `sections.len()`. From then on `PbRun::section()` is `None`,
so every hook returns early. **The old policy takes over**, with three differences from a legacy run:
- `session.rs:508-530`: while `s.pb.is_some()`, a death ends the attempt. There is no rollback, so the
  Lance 2 and Champion 2 rollbacks of pg-canon5 would be game overs.
- The options save and `walk_grass_cost` 400 stay on for the whole run (`cli.rs`). Neither has been
  played past Misty.
- `--until <stage>` works for any stage name in the table above.

What reads the playbook, and what does not:

| playbook-aware (only while a section covers the stage) | policy-only (all of legs/legs2/legs3/dexfin/shop/items) |
| --- | --- |
| wild encounters: `dex::wild_battle` -> `pbook::encounter` (catch / fight / run) | route and stage order, and which trainers the walk meets (plan + `forced-audit.md`) |
| every battle menu: `battle.rs:1212` -> `pb_turn` (`trainer_action` / `wild_action`) | shopping: `shop::mart_topup` constants and the plan's `marts` |
| trainer `pre` field rules: `pbook::pre_fight`, called only from `early::preheal` and before Misty | Center heals (`center_heal` conditions), the League preheal, Mewtwo PP prep (`legs2.rs:2046`) |
| optional trainers: `early::pb_optional` (early.rs / early2.rs only) | move learning (`sim::replace_slot`, the plan's `keep_moves`), TMs/HMs, Rare Candies, stones, trades, gifts (`dex::dex_hook` from the plan's specials) |
| hunts after a stage, section-end field rules and resets (`pbook::stage_done`, generic) | the dex fill (`legs3.rs` dex-fill, `dexfin.rs`), PC deposits/withdrawals, Repels, the Master Ball (`WildPlan::Master`, `battle.rs:1707`) |
| `params` read by name (`cerulean_mart`, `cerulean_hidden_candy`, `mtmoon_potion`, ...) | the battle policy itself (`battle.rs` non-pb branch: sim policy, X items, switches, Full Restores) |

Traps for the first section past Misty (found reading the code; none has been played yet):
- **A trainer without a plan in a live section gets the engine's fallback**: repeat the last move, then the
  strongest damaging move with PP, then run (`engine.rs:221-237`, `resolve`). It does not fall back to
  the old policy. No X item, switch or Full Restore happens unless a rule asks for it. Every boss needs rules.
- **Safari**: in playbook mode `dex::wild_battle` sends every wild battle to `battle::fight` and never
  reaches `safari_battle` (`dex.rs:411-433` returns before the `BATTLE_TYPE_SAFARI` check;
  `decompiled/include/constants/battle.h:54`). A Safari battle has no Fight menu, so this breaks.
- **Arena Trap**: the old code's "Diglett/Dugtrio: fight, cannot run" guard (`dex.rs`,
  `decompiled/src/battle_main.c:3031,3203`) is skipped in playbook mode. A `run` rule on Diglett loops forever.
- **Statics** (Snorlax, Mewtwo) are wild battles. They go to `pbook::encounter` and need encounter
  entries; the Master Ball needs an `Act::Ball("ITEM_MASTER_BALL")` rule.
- `PbRun.lost` is not kept across a resume (harmless after the lab).

## 3. Minimal design (base case)

**Principle**: the playbook decides what a human decides in the moment: moves, items in battle, catch or
run, heals between fights, resets. The controller keeps what is fixed route knowledge: walking, menus,
puzzles (Silph, Mansion, Icefall, Victory Road), HM use, scripted scenes, the PC, the HoF soft reset.
The route skeleton stays the controller's stage list (plan 2013). playbook.md shows that logistics as
section notes.

Sections (`until` = the controller stage that ends each one; ids proposed):

| # | id | stages covered (until in bold) | Main97 split it maps to (`video-analysis/wr-3.25.25-main97.md`) |
| --- | --- | --- | --- |
| 1 | `bill` | rival-cerulean, nugget-bridge, **bill** | Bill 38:10 |
| 2 | `rocktunnel` | dig-grunt .. bike, **rock-tunnel** | Bike 46:14, Rock Tunnel 55:39 |
| 3 | `hideout` | lavender .. giovanni1, **hideout-out** | Giovanni 1 1:04:56 |
| 4 | `tower` | hm02-trip .. fly-celadon, **snorlax** | Snorlax 1:19:47 |
| 5 | `koga` | cycling-road .. warden, **koga** | Koga 1:31:42 |
| 6 | `blaine` | teach-surf .. **blaine** | Blaine 1:42:54 |
| 7 | `sevii1` | sevii-boat .. **sevii** | Sevii 1:58:07 |
| 8 | `silph` | celadon-shopping .. **sabrina** | Sabrina 2:11:54 |
| 9 | `giovanni3` | erika, **giovanni** | Erika 2:14:50, Giovanni 3 2:23:53 |
| 10 | `victory` | route22, victory-road, **indigo-mart** | Start E4R1 2:36:05 |
| 11 | `league1` | lorelei .. **hall-of-fame** | Champ 1 2:48:50 |
| 12 | `postgame` | hof1-reset .. warehouse, **celio-sapphire** | Icefall 2:58:24, Warehouse 3:07:48 |
| 13 | `mewtwo` | mewtwo, **league2-entry** | (inside Lorelei 2 3:13:59) |
| 14 | `league2` | lorelei-2 .. **hall-of-fame-2** | Champ 2 3:24:12, End 3:25:25 |

Known differences between the controller's order and Main97's, left alone in the base case:
- Main97 fights Surge after the Poké Flute (the Vermilion save at 1:17 shows 2 badges). The controller
  fights Surge before the Tower.
- Main97 gives the Gold Teeth after Erika. The controller visits the Warden before Koga.
- Main97 has all 60 caught before E4 R1 ("Start E4R1 (60,60)"). Plan 2013's dex placement is not known
  to do that. This is the one structural change the base case must make (workstream D): the post-HoF
  fill cost pg-canon5 about 5 400 s.

Schema changes (`playbook/schema.rs`; all optional fields with `#[serde(default)]`, so `p7-misty` still parses):
- `Section.shops: [{at: stage, mart: MAP_*, buy: [[ITEM, n]], sell: [[ITEM, n]]}]`. The executor applies
  these where a stage calls `shop::mart_topup` (an override, keyed by stage + mart). Without it, the
  controller's constants stay, and playbook.md only shows them in the notes. A human route document needs
  its purchases, so this is worth the small change.
- `Section.logistics: [String]` (or reuse `notes`), filled from the controller: moves learned and
  forgotten, TMs/HMs, evolutions, trades, deposits. Rendered, never executed.
- No new `Act` or `Cond` is needed for the base case. `item` covers Full Restore, X items and Revive;
  `switch(n)` and `ball` exist; `HaveGe`, `HpFracLe`, `FoeColor`, `Trainer` and `LevelGe` cover the
  League rules. A Mewtwo SpA-IV branch (NEXT later list) waits for after the base case.

Engine: unchanged, apart from `section_index_for` tests with the new stage names.

Executor (`play/pbook.rs`, `play/dex.rs` pb branch, plus one call per trainer fight in legs*):
1. Safari: in pb mode, route `BATTLE_TYPE_SAFARI` to `safari_battle(s, decision == Catch)`.
2. Arena Trap: force `Fight` over `Run` for Diglett/Dugtrio, and log it as a model-vs-actual event.
3. Call `pbook::pre_fight(s, trainer)` before the boss fights in legs/legs2/legs3, as `early::preheal`
   does. `pb_optional` stays as it is for any optional trainer a section lists.
4. `shops` override in `shop::mart_topup` (only if a section defines it).
5. Death policy: unchanged (a death ends the attempt). The base case must therefore have rules good
   enough to survive the League without rollbacks.

Render (`playbook/render.rs`): it is generic per section (sites, encounter tables, trainers). New work:
render `shops` and `logistics`, the static encounters, and a League table (Full Restore / Revive
thresholds per fight). Regenerate `playbook.md` and `playbook-notes.md` at every merge.

Simulator (`playbook/simx.rs`, `compose.rs`): **not extended in the base case**. Required: `pbsim` must
ignore sections after Misty (or stop at the last stage in `calib.json`), so (a) and (b) stay exactly
as they are for p7. Check that `pbsim --playbook <extended> --n 400` reproduces p7's numbers.

Where the old policy's decisions become playbook rules (base case = distil what the controller does now):

| decision | old home | playbook form |
| --- | --- | --- |
| boss moves (rivals x5, leaders, Giovanni x3, E4 x2, Champion x2) | `battle.rs` sim policy | `trainers[].mons[].rules` per species, `default` = the best STAB/super-effective move |
| X Special / X Speed openers, Full Restore / Super Potion / Revive thresholds | `battle.rs` | `rules` with `FoeTurnLt`, `HpFracLe`, `HaveGe` (Main97 carries X Special x20, `wr-3.25.25-main97.md` 2:11) |
| heals between fights | `center_heal`, preheal | section `field` and trainer `pre` (Potions/Full Restores in the field) |
| catch or run per species and site | `dex.rs` plan rules | `encounters[]` per section; Master Ball on Mewtwo |
| hunts for missing species | plan `hunts` / dex-fill | `hunts[]` with `max_s` budgets |
| purchases | `shop.rs` | `shops[]` (optional, see above) |
| resets | none past Misty | `resets[]` keyed to the timer: base case "timer > Main97 split + 15 min" per section (guess, placeholder for the optimiser) |

Stays controller behaviour: walking, menus, text, HMs, puzzles, Safari mechanics, PC, trades and gifts,
evolutions, move learning (rendered as logistics), the HoF soft reset, the Seagallop and Celio scenes.

## 4. Parallel development: resume points exist

`play` resumes from any checkpoint of any run without replaying from power-on:

```sh
target/release/frlg-human play --playbook <pb.json> --seed S \
  --resume $FRLG_ARTIFACTS/runs/human-play/<src-run> --from <stage> --until <stage> \
  --out $FRLG_ARTIFACTS/runs/human-play/<new> --states $FRLG_ARTIFACTS/states/human-play/<new>
```

`Session::resume` (`session.rs:263-330`) reads `<src>/run.ilog`, `events.jsonl` and `checkpoints.jsonl`.
It loads the absolute `state_file` of the `--from` checkpoint, checks its RAM hash, and writes to `--out`.
The result is still one input log from boot, so `play-verify` and `frlg video` work on it.
`--force-rollback`, `--retries` and `--fallback-battle` are debug flags.

Start states:
- **Misty, current playbook**: `runs/human-play/pbhunt-p7-s82..96` (14 runs end at `misty`; s81 and s92 died).
- **Later boundaries**: none exist yet under the playbook's party. Phase 0 (below) creates them by
  playing p7 from a Misty state with the old policy to `hall-of-fame-2`, once per seed.
- Until then, workstreams can develop on the legacy states `states/human-play/1122-lgdescent-s11-v4-final/`
  (koga ... hall-of-fame-2) and `.../pg-canon5/`. Those come from another plan and party, so they are for
  development only. Re-check every section on the chained playbook states before accepting it.

Timings (measured 2026-11-28 unless marked):
- Power-on to Brock alone: 35 k frames in 161 s (about 220 fps, one process, release build).
- Power-on to Misty: about 101-116 k frames. That is about 8 min alone, and 9-44 min each with 16 in
  parallel (pbp9 batch: 551-2 666 s, because of load).
- Full game (guess): Main97's 3:25 is about 735 k frames, and our base case is likely 4-4.5 h of game, so
  0.9-1.0 M frames (pg-canon5 needed 1.33 M with the post-HoF fill). At 150-220 fps that is **1.2-1.9 h
  alone, 2-4 h each under full load**.
- Build: `cargo build --release -p frlg-human` took 11 s (sccache warm).

## 5. Memory and parallelism

Peak RSS of one `play` process to Brock: **136 MB** (measured). Later sections probably need more,
because the event log and map graphs grow (guess: under 500 MB). So 16 processes use 2-8 GB of the 11 GB.
**CPU is the limit, not memory**: run at most 12-14 plays at once on the 16 cores, and leave room for
agents and cargo. Do not play while the video renders, because it uses every core.

## 6. The video

`target/release/frlg video --rom $FRLG_ARTIFACTS/rom/pokeleafgreen.gba --input <run>/run.ilog
--overlay <run>/events.jsonl --plan <run>/playbook.json -o ~/videos/<name>.mp4`
(`human-run/VIDEO.md`; first run `frlg-human play-verify --playbook ... <run>`; the split P50 column is
"-" past Misty because there is no sim file).

Files it writes next to `-o` (`crates/frlg-route/src/video.rs:275-288,1034`):
- `<name>.pcm.tmp`: raw audio of the whole run, deleted by the program at the end. Two 0-byte leftovers
  of killed renders are in `$FRLG_ARTIFACTS/videos/`.
- `<name>.ass`: the panels.

**So render with `-o ~/videos/<name>.mp4`** (`/home/agent`, on the sandbox disk with 22 GB free; it dies
with the sandbox). Then copy only `<name>.mp4` and `<name>.ass` into `$FRLG_ARTIFACTS/videos/`.
Cost (VIDEO.md, measured on the 1122 run): about 98 fps overall, so 0.9-1.0 M frames take about 2.5-3 h
and make about 2.2-3 GB (v4-full is 3.8 GB).

**Blocker**: `$FRLG_ARTIFACTS/videos` holds 11 GB against its 12 GB cap (`bin/frlg-artifacts-gc`), and
NEXT.md says to ask before deleting old videos. The final video does not fit until the human frees about
3 GB (for example the 4.2 GB `1122-lgdescent-s11-full.mp4` or the 3.8 GB `-v4-full.mp4`) or raises the cap.

## Work plan: phase 0, then four parallel workstreams

Section content goes in **per-section fragment files** so that agents never edit the same JSON:
`human-run/playbook/sections/<id>.json` (trainers, field, resets, shops, logistics) and
`sections/<id>.enc.json` (encounters, hunts). A stdlib tool `playbook/tools/assemble.py` builds
`playbook.json` from `p7-misty`'s sections plus the fragments in table order. Only the integrator
(workstream A) runs it, renders `playbook.md` and commits the result.

**Phase 0 (workstream A, serial, first, about 3-4 h of wall clock)**
- Files: `playbook/schema.rs` (`shops`, `logistics`), `playbook/render.rs`, `playbook/simx.rs` (guard),
  `play/pbook.rs`, `play/dex.rs` (Safari and Arena Trap in pb mode), `shop.rs` (shops override),
  `playbook/tools/assemble.py`.
- Smoke run: p7 from `pbhunt-p7-s83..90 --from misty --until hall-of-fame-2` with the old policy. This
  finds controller rot under plan 2013 + `walk_grass_cost` 400, and produces the **chained boundary
  states** that workstreams B to E start from. Fix only crashes, stuck walks and wrong maps there; log
  deaths as data.
- After that A is the integrator. It merges branches, assembles, renders, keeps `md_is_current` and
  pbsim's p7 numbers green, and owns `human-run/NEXT.md`. At the end it plays the final runs: 12-14
  seeds from power-on with `--until hall-of-fame-2`, picks a finisher, runs `play-verify`, and renders
  the video under `~/videos`.

**B: Kanto mid-game, sections 1-4 (bill, rocktunnel, hideout, tower)**
- Files: `sections/{bill,rocktunnel,hideout,tower}.json`, plus `early2.rs` (stages after misty) and the
  `legs.rs` functions giovanni1 .. snorlax (the `pre_fight` calls).
- Content: rival-cerulean, the Nugget Bridge and Route 24/25 trainers, the S.S. Anne rival, the Rocket
  Hideout and Giovanni 1, the Tower rival, Marowak, Surge.

**C: Kanto late game, sections 5-10 (koga .. victory)**
- Files: `sections/{koga,blaine,sevii1,silph,giovanni3,victory}.json`, plus the `legs.rs` functions
  cycling-road .. koga and `legs2.rs` teach-surf .. indigo-mart.
- Content: Koga, Blaine, the Silph rival and Giovanni 2, Sabrina, Erika, Giovanni 3, rival 7, and the
  Victory Road trainers.

**D: the dex, 60 caught before E4 R1 (Main97's structure), all sections' encounters**
- Files: `sections/*.enc.json` (every section), `play/dex.rs` (non-pb parts), `play/dexfin.rs`, and a
  plan copy if the specials need re-anchoring (`plans/` is legacy, so a new file goes next to
  `2013-death-resets.md`).
- Content: catch/run tables per site, Safari, the Power Plant, the Mansion, the Berry Forest, static
  rules (Snorlax KO or run; Mewtwo: Master Ball). Specials stay controller-side but are listed as
  logistics: trades (Farfetch'd for Spearow, `decompiled/src/data/ingame_trades.h:66-80`), evolutions,
  the Clefairy coin buy, the fossil.
- Goal: `oak-scene` finds 60 or more, so no `dex-fill` stage runs (`decompiled/data/maps/PalletTown/scripts.inc:57`).

**E: League and postgame, sections 11-14 (league1, postgame, mewtwo, league2)**
- Files: `sections/{league1,postgame,mewtwo,league2}.json`, plus `legs2.rs` lorelei .. hall-of-fame and
  `legs3.rs` (the boss `pre_fight` calls, the Mewtwo encounter).
- Content: E4 R1 with the Blastoise carry, the Warehouse admins, Mewtwo (`decompiled/data/maps/CeruleanCave_B1F/scripts.inc:37`),
  E4 R2 with Mewtwo as the carry (Main97: Fire Blast seen at 3:13, `wr-3.25.25-main97.md`), and Full
  Restore / Revive / Max Elixir thresholds.
- Goal: no death in 8 resumed seeds per League fight. Playbook mode has no rollbacks, and this is where
  pg-canon5 needed six of them.

Rules for every workstream agent: `git merge human-run` first; own scratch prefix `ext-<ws>-`; outputs
under `runs/human-play/ext-<ws>-*`; develop by `--resume <boundary run> --from <stage> --until <section end>`
on 8 seeds; commit fragments and journal entries as you go; never `pkill -f`, never `rm`; at most 3
plays at once per workstream (4 workstreams x 3 = 12 processes).

Acceptance for the base case: a section is done when 8 resumed seeds from the chained phase-0 states
reach its `until` with no stuck walk or controller error. Deaths are recorded, not optimised. The whole
plan is done when one power-on seed reaches `hall-of-fame-2`, `play-verify` passes, and the video is
rendered. The ledger and NEXT.md then say "tier 1 only".
