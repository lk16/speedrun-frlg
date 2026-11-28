//! The head of the route: power-on to the Route 4 Pokémon Center before Mt. Moon (`mt-moon-pc`),
//! in the plan's segment order (`crates/frlg-human/src/route.rs` prologue: `boot` .. `starter`,
//! `rival-lab`, `exit-lab`, `to-viridian`, `route1-encounters`, `parcel`, `deliver`, `tutorial`,
//! `to-forest`, `route2-encounters`, `forest`, `forest-encounters`, `forest-trainers`, `to-pewter`,
//! `pewter-gym-trainer`, `brock`; then `leg_pewter_cerulean`'s `route3`, `route3-trainers`).
//!
//! Review round 1 (`human-run/PROMPT.md`, items 1-19 of
//! `human-run/video-analysis/1122-lgdescent-human-review.md`) is what this module answers:
//!
//! - **Starter phase** (items 1, 3): a quiet wild-encounter seed picked at the title, then the
//!   starter's genome picked with the plan's manip dials (`manip.rs`, `docs/tricks/starter-manip.md`),
//!   with the human's press errors drawn from the plan's `p_hit`; every miss is a soft reset off the
//!   timer, counted and timed. One-letter rival name when the plan says so.
//! - **Options** (item 2): text Fast, battle scene off, battle style Set, at the first menu that
//!   offers them (the bedroom: the title menu has no OPTION on a fresh cart, `main_menu.c:23-24`).
//! - Potions on the way (item 9), the starter never faints (item 10, a dead branch), no Center
//!   before Brock (item 12), the Pewter mart per the plan (item 13), no Repel on Route 3/4 (item 14),
//!   Route 4 per the plan (items 18, 19).
//!
//! The R3 model's plan keys (`rival_name_len`, `early_potions`, `tm39_sell`, `pewter_balls`,
//! `route4_magikarp`, `mt_moon_heal`; `params.rs`) decide each of those choices, so the controller plays
//! whatever CURRENT says.
use frlg_emu::{keys, SaveState};
use frlg_route::Feed;
use serde_json::json;

use super::names::{id, names};
use super::prims::{settle, wait_until};
use super::session::{PResult, PlayError, Session, Stage};
use super::walk::{go, go_face, go_map, go_to, here, Node, Opts};
use super::FPS;

// ------------------------------------------------------------------------------------------------
// ------------------------------------------------------------------------------------------------
// Small RAM helpers.

/// `gTasks[i].data[k]` of the active task running `func` (`struct Task`,
/// `decompiled/include/task.h`: `func` 0x0, `isActive` 0x4, `data[16]` from 0x8, 40 bytes each).
fn task_data(s: &mut Session, func: &str, k: u32) -> Option<i16> {
    let g = s.sym("gTasks");
    let syms = s.obs.symbols().clone();
    let emu = s.hf.rec.emu();
    (0..16u32).find_map(|i| {
        let base = g + i * 40;
        let active = emu.read8(base + 4) != 0
            && matches!(syms.covering(emu.read32(base)), Some((n, _)) if n == func);
        active.then(|| emu.read16(base + 8 + 2 * k) as i16)
    })
}

fn task(s: &mut Session, func: &str) -> bool {
    s.obs.task_active(s.hf.rec.emu(), func)
}

fn cb2(s: &mut Session, name: &str) -> bool {
    s.obs.callback2_is(s.hf.rec.emu(), name)
}

/// `gRngValue` (`decompiled/src/random.c:5`).
fn rng_value(s: &mut Session) -> u32 {
    s.obs.rng(s.hf.rec.emu())
}

/// The party's first mon: personality and the six IVs (HP, Atk, Def, Spe, SpA, SpD) from the
/// decrypted misc substruct (`struct PokemonSubstruct3`, `decompiled/include/pokemon.h:40-57`: the
/// IV word at offset 4, five bits each in that order), and the nature `personality % 25`
/// (`GetNature`, `decompiled/src/pokemon.c:5020-5023`).
fn starter_genome(s: &mut Session) -> (u32, [u32; 6], u8) {
    let a = s.sym("gPlayerParty");
    let emu = s.hf.rec.emu();
    let raw = emu.read_bytes(a, 100);
    let u32_at = |o: usize| u32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]]);
    let pid = u32_at(0);
    let key = pid ^ u32_at(4);
    // Substruct order per personality % 24 (`decompiled/src/pokemon.c:2817-2895`): position of
    // type 3 (misc).
    let pos_misc: [u8; 24] = [
        3, 2, 3, 2, 1, 1, 3, 2, 3, 2, 1, 1, 3, 2, 3, 2, 1, 1, 0, 0, 0, 0, 0, 0,
    ];
    let o = 0x20 + pos_misc[(pid % 24) as usize] as usize * 12 + 4;
    let w = u32_at(o) ^ key;
    let ivs = std::array::from_fn(|i| (w >> (5 * i)) & 31);
    (pid, ivs, (pid % 25) as u8)
}

/// `Random()`'s LCG (`decompiled/src/random.c:9-13`: `gRngValue = 1103515245 * x + 24691`, return
/// the top 16 bits).
fn lcg(x: u32) -> u32 {
    x.wrapping_mul(1_103_515_245).wrapping_add(24_691)
}

/// What `CreateBoxMon` draws from `gRngValue` = `x`: `Random32()` = low half first, then two IV
/// words (`decompiled/src/pokemon.c:1778,1836-1852`, `include/random.h:14`).
fn genome_from(x: u32) -> (u32, [u32; 6], u8) {
    let a = lcg(x);
    let b = lcg(a);
    let c = lcg(b);
    let d = lcg(c);
    let pid = (a >> 16) | ((b >> 16) << 16);
    let w1 = c >> 16;
    let w2 = d >> 16;
    let ivs = [
        w1 & 31,
        (w1 >> 5) & 31,
        (w1 >> 10) & 31,
        w2 & 31,
        (w2 >> 5) & 31,
        (w2 >> 10) & 31,
    ];
    (pid, ivs, (pid % 25) as u8)
}

/// Encounters among the first `window` rate tests from wild-RNG state `state` at the map rate
/// `rate` (`decompiled/src/wild_encounter.c:302-332`: `16 * rate` plus the miss buff
/// `buff * 16 / 200`, the buff growing by `rate` per miss and reset on a hit, `:760-784`; LCG
/// `WildEncounterRandom`, `:667-671`). The manip model's quiet tier is defined on 60 tests at the
/// forest's rate 14 (`docs/tricks/starter-manip.md` 3.4, `manip.rs` `quiet_p`), so the controller
/// uses the same definition.
fn wild_hits(state: u32, window: u32, rate: u32) -> u32 {
    let mut r = frlg_rng::WildRng(state);
    let mut buff = 0u32;
    let mut hits = 0;
    for _ in 0..window {
        let v = r.random() as u32;
        let rr = (rate * 16 + buff * 16 / 200).min(1600);
        if v % 1600 < rr {
            hits += 1;
            buff = 0;
        } else {
            buff += rate;
        }
    }
    hits
}

// ------------------------------------------------------------------------------------------------
// In-stage snapshots (the starter phase restarts from power-on without a checkpoint per attempt).

struct Snap {
    state: SaveState,
    rec_len: usize,
    ev_len: usize,
    new_game: Option<u64>,
}

fn snap(s: &mut Session) -> PResult<Snap> {
    Ok(Snap {
        state: s.hf.save_state()?,
        rec_len: s.hf.rec.frames(),
        ev_len: s.log.events.len(),
        new_game: s.log.new_game_frame,
    })
}

fn restore(s: &mut Session, sn: &Snap) -> PResult<()> {
    s.hf.emu()
        .load_state(&sn.state)
        .map_err(|e| e.to_string())?;
    s.hf.rec.truncate(sn.rec_len);
    s.log.events.truncate(sn.ev_len);
    s.log.new_game_frame = sn.new_game;
    Ok(())
}

// ------------------------------------------------------------------------------------------------
// Boot, title, intro, names.

/// `Task_TitleScreenMain`'s `tSceneNum` (data 0) is `TITLESCREENSCENE_RUN` (3) and its `tState`
/// (data 1) is 1, where A or START is read (`decompiled/src/title_screen.c:22-27,443-444,615-653`).
fn title_ready(s: &mut Session) -> bool {
    task_data(s, "Task_TitleScreenMain", 0) == Some(3)
        && task_data(s, "Task_TitleScreenMain", 1) == Some(1)
}

/// Power-on to the title screen taking input: A skips the copyright screen and the intro and the
/// title's animation (`title_screen.c:452-460`), each press late by `U{0..N}`.
fn boot_to_title(s: &mut Session) -> PResult<()> {
    let obs = s.obs.clone();
    let ready = std::cell::Cell::new(false);
    // `human_mash_until` takes an `Emu` predicate; the title task is read through a copy of the
    // observer and the symbol table.
    let g = s.sym("gTasks");
    let syms = obs.symbols().clone();
    s.hf.human_mash_until("the title screen", keys::A, 4000, |e| {
        let r = (0..16u32).any(|i| {
            let base = g + i * 40;
            e.read8(base + 4) != 0
                && matches!(syms.covering(e.read32(base)), Some((n, _)) if n == "Task_TitleScreenMain")
                && e.read16(base + 8) == 3
                && e.read16(base + 10) == 1
        });
        ready.set(r);
        r
    })?;
    if !title_ready(s) {
        return Err(PlayError::Fatal("title screen not ready".into()));
    }
    Ok(())
}

/// Press A once on the title, `d` frames after it became ready, and run to the title exit
/// (`SetTitleScreenScene_Cry`: 90 frames of cry, the fade, then `SeedRngAndSetTrainerId` and
/// `ResetMenuAndMonGlobals` -> `SeedWildEncounterRng(Random())`, `title_screen.c:708-737`,
/// `new_game.c:103`). Returns the wild-RNG state (`sWildEncounterData.rngState`).
fn title_press(s: &mut Session, d: usize) -> PResult<u32> {
    s.hf.idle(d)?;
    s.hf.tap(keys::A)?;
    if task_data(s, "Task_TitleScreenMain", 0) != Some(5) {
        return Err(PlayError::Fatal(format!(
            "title A at +{d} not registered (scene {:?})",
            task_data(s, "Task_TitleScreenMain", 0)
        )));
    }
    for _ in 0..400 {
        if !cb2(s, "CB2_TitleScreenRun") {
            break;
        }
        s.hf.step(0)?;
    }
    Ok(s.obs.wild_data(s.hf.rec.emu()).rng_state)
}

/// Title-frame scan (the human's table, built on the emulator from the title screen he is
/// looking at): the first press offset at or after `from` whose wild seed has at most
/// `max_hits` encounters in the model's quiet window. Returns (offset, wild state, hits).
fn scan_title(
    s: &mut Session,
    at: &Snap,
    from: usize,
    cap: usize,
    window: u32,
    max_hits: u32,
) -> PResult<Option<(usize, u32, u32)>> {
    for d in from..from + cap {
        restore(s, at)?;
        let st = title_press(s, d)?;
        let h = wild_hits(st, window, 14);
        if max_hits == 0 || h <= max_hits {
            restore(s, at)?;
            return Ok(Some((d, st, h)));
        }
    }
    restore(s, at)?;
    Ok(None)
}

/// After the title exit. On a cart with no save (`SAVE_STATUS_EMPTY`) there is no menu: the main
/// menu's task sets `MAIN_MENU_NEWGAME` and executes it at once (`decompiled/src/main_menu.c:
/// 306-318,418-474` -> `StartNewGameScene`). The first frame of `CB2_NewGameScene` is the New Game
/// selection that starts the run timer (`human-run/PROMPT.md`, *The target*; the old prefix used
/// the same point, frame 639). A runner with a save on the cart pays a DOWN + A on the menu more
/// (off the timer).
fn new_game(s: &mut Session) -> PResult<u64> {
    if s.plan.params.options_save {
        // The cart has a save, so the main menu is shown: CONTINUE is row 0, NEW GAME row 1
        // (`main_menu.c:38-39`, `Task_HandleMenuInput` `tCursorPos` = data[1]); input is read once
        // the fade is done (`:410-416`).
        let obs = s.obs.clone();
        for _ in 0..900 {
            if cb2(s, "CB2_NewGameScene") {
                break;
            }
            if obs.task_active(s.hf.rec.emu(), "Task_HandleMenuInput")
                && !super::prims::fade_active(s)
            {
                let row = task_data(s, "Task_HandleMenuInput", 1);
                s.hf.press(if row == Some(0) { keys::DOWN } else { keys::A })?;
            } else {
                s.hf.step(0)?;
            }
        }
    }
    wait_until(s, "New Game", 900, |s| cb2(s, "CB2_NewGameScene"))?;
    let f = s.frame();
    s.log.new_game_frame = Some(f);
    s.log.push(
        f,
        "split",
        "New Game selected: timer starts",
        json!({"frame": f}),
    );
    Ok(f)
}

/// Oak's speech to the player naming screen (the boy/girl menu's default is BOY; A takes it).
fn intro_to_naming(s: &mut Session) -> PResult<()> {
    let obs = s.obs.clone();
    s.hf.human_mash_until("the naming screen", keys::A, 8000, |e| {
        obs.callback2_is(e, "CB2_NamingScreen")
    })?;
    let obs = s.obs.clone();
    wait_until(s, "the naming screen input", 400, |s| {
        obs.naming_screen_accepting_input(s.hf.rec.emu())
    })
}

/// The player's naming screen, already taking input: one letter (A on the cursor's letter),
/// START (cursor to OK, `naming_screen.c:1485`), then the OK press at exactly `n` frames after
/// the screen began taking input. The screen restarted timer 1 on entry and reseeds `gRngValue`
/// from it on exit (`naming_screen.c:427-428,716-723`), so `n` is the naming dial of the manip
/// (`docs/tricks/starter-manip.md` 1.1).
fn player_name(s: &mut Session, n: usize) -> PResult<()> {
    let f0 = s.frame();
    s.hf.press(keys::A)?;
    s.hf.press(keys::START)?;
    let target = f0 + n as u64;
    if s.frame() >= target {
        return Err(PlayError::Fatal(format!(
            "naming OK target {n} too early (letter + START took {} frames)",
            s.frame() - f0
        )));
    }
    while s.frame() < target {
        s.hf.step(0)?;
    }
    s.hf.tap(keys::A)?;
    Ok(())
}

/// `Task_OakSpeech_HandleRivalNameInput` (`decompiled/src/oak_speech.c:1413-1440`): row 0 is NEW
/// NAME, then the presets (`sRivalNameChoices`, `:649-658`; LeafGreen RED first). `len == 1`: NEW
/// NAME, the naming screen opens empty with the cursor on the first letter (`naming_screen.c:494,
/// 2114`): A, START, A. Otherwise the shortest preset (3 letters: RED on LeafGreen row 1, KAZ on
/// FireRed row 3).
fn rival_name(s: &mut Session, len: u64) -> PResult<()> {
    let obs = s.obs.clone();
    s.hf.human_mash_until("the rival name menu", keys::A, 4000, |e| {
        obs.task_active(e, "Task_OakSpeech_HandleRivalNameInput")
    })?;
    s.hf.idle(4)?;
    if len == 1 {
        super::prims::press_until(s, "the rival naming screen", keys::A, 600, |s| {
            cb2(s, "CB2_NamingScreen")
        })?;
        let obs = s.obs.clone();
        wait_until(s, "the rival naming input", 400, |s| {
            obs.naming_screen_accepting_input(s.hf.rec.emu())
        })?;
        s.hf.press(keys::A)?;
        s.hf.press(keys::START)?;
        s.hf.idle(2)?;
        super::prims::press_until(s, "the rival name saved", keys::A, 600, |s| {
            !cb2(s, "CB2_NamingScreen")
        })?;
    } else {
        let lg = s.plan.params.version == "LG";
        if lg {
            s.hf.press(keys::DOWN)?;
        } else {
            s.hf.press(keys::UP)?;
            s.hf.press(keys::UP)?;
        }
        s.hf.idle(2)?;
        super::prims::press_until(s, "the rival preset taken", keys::A, 600, |s| {
            !task(s, "Task_OakSpeech_HandleRivalNameInput")
        })?;
    }
    Ok(())
}

/// The rest of Oak's speech, to the bedroom with control.
fn intro_to_bedroom(s: &mut Session) -> PResult<()> {
    let obs = s.obs.clone();
    s.hf.human_mash_until("the bedroom", keys::A, 8000, |e| {
        obs.callback2_is(e, "CB2_Overworld") && obs.player_can_step(e)
    })?;
    Ok(())
}

/// START -> OPTION in the bedroom, the first menu that has it: text speed FAST (row 0, MID ->
/// FAST), battle scene OFF (row 1), battle style SET (row 2), B saves and leaves
/// (`decompiled/src/option_menu.c`: `MENUITEM_*` rows, `CloseAndSaveOptionMenu`; text costs
/// `sTextSpeedFrameDelays` 4 frames per character at MID and 1 at FAST,
/// `new_menu_helpers.c:27-31`; scene off sets `HITMARKER_NO_ANIMATIONS`, `battle_main.c:2259`).
fn options(s: &mut Session) -> PResult<()> {
    let f0 = s.frame();
    super::menu::open_start(s)?;
    let r = super::items::start_row(s, 5)?;
    super::menu::start_menu_pick(s, r)?;
    let obs = s.obs.clone();
    wait_until(s, "the option menu", 600, |s| {
        obs.option_menu_accepting_input(s.hf.rec.emu())
    })?;
    // (row, wanted value)
    for (row, want) in [(0u16, 2u16), (1, 1), (2, 1)] {
        for _ in 0..12 {
            if obs.option_menu_cursor(s.hf.rec.emu()) == Some(row) {
                break;
            }
            s.hf.press(keys::DOWN)?;
            s.hf.idle(1)?;
        }
        for _ in 0..6 {
            if obs.option_menu_setting(s.hf.rec.emu(), row as u32) == Some(want) {
                break;
            }
            s.hf.press(keys::RIGHT)?;
            s.hf.idle(1)?;
        }
    }
    s.hf.press(keys::B)?;
    super::items::close_to_field(s)?;
    let emu = s.hf.rec.emu();
    let fast = obs.options_text_speed(emu) == Some(frlg_route::observe::TEXT_SPEED_FAST);
    let off = obs.options_battle_scene_off(emu) == Some(true);
    let set = super::battle_ram::battle_style_set(&obs, emu);
    if !(fast && off && set) {
        return Err(PlayError::Fatal(format!(
            "options not saved: fast {fast}, scene off {off}, style set {set}"
        )));
    }
    s.event(
        "decision",
        format!(
            "options: text FAST, battle scene OFF, battle style SET (first menu that offers them; {} frames)",
            s.frame() - f0
        ),
        json!({"text_speed": "fast", "battle_scene": "off", "battle_style": "set", "frames": s.frame() - f0}),
    );
    Ok(())
}

// ------------------------------------------------------------------------------------------------
// The starter phase.

const LAB: &str = "MAP_PALLET_TOWN_PROFESSOR_OAKS_LAB";
const PALLET: &str = "MAP_PALLET_TOWN";
/// The Squirtle ball (`PalletTown_ProfessorOaksLab/map.json` object 6 at (9, 4)); the player
/// stands below it and faces up.
const BALL: (i16, i16) = (9, 4);
/// Frames the human leaves between the naming screen taking input and his OK press (the letter
/// and START fit comfortably: two presses, each late by at most `jitter_n`). A guess for the
/// human's timer target; with one dial (`manip.dials` 1) this frame is fixed.
const NAMING_N0: usize = 24;
/// Title offsets the human's table starts at (half a second after the title is up: a guess).
const TITLE_FROM: usize = 30;
/// The longest ball wait the table covers (frames).
const BALL_JMAX: usize = 15_000;

/// Bedroom -> Pallet -> Oak's trigger at the north exit ((12, 1), `PalletTown/map.json`
/// coord_events, `PalletTown_EventScript_OakTriggerLeft`) -> his scene into the lab -> the
/// starter offer (lab scene var 2, `ChooseStarterScene`) -> stand below the Squirtle ball facing it.
/// The bedroom PC's new-game Potion (`gNewGamePCItems`, `decompiled/src/player_pc.c:99-102`): the PC
/// is the bg event at (1, 1) of `PalletTown_PlayersHouse_2F/map.json`; ITEM STORAGE, WITHDRAW ITEM
/// (`sMenuActions_TopMenu`, `sMenuActions_ItemPc`, `player_pc.c:85-97`), the Potion row and its
/// WITHDRAW (`item_pc.c` `Task_ItemPcMain` -> `Task_ItemPcSubmenuRun` -> `Task_ItemPcWithdraw`; one
/// Potion, no quantity box), then B back out. Every menu's cursor starts on its first row.
fn bedroom_pc_potion(s: &mut Session) -> PResult<()> {
    let room = "MAP_PALLET_TOWN_PLAYERS_HOUSE_2F";
    let f0 = s.frame();
    // Below the PC, then a hand turn up: `walk::face` settles, and a settle A facing the PC opens it
    // and runs its menus by mashing (it emptied the PC and then looped on "There are no items").
    go(s, room, 1, 2, &Opts::default())?;
    for _ in 0..6 {
        if super::ram::Ram::new(&s.obs).player_facing(s.hf.rec.emu()) == 2 {
            break;
        }
        wait_until(s, "free below the PC", 120, super::prims::is_free)?;
        s.hf.late()?;
        s.hf.step(keys::UP)?;
        s.hf.idle(8)?;
    }
    wait_until(s, "free facing the PC", 120, super::prims::is_free)?;
    s.hf.press(keys::A)?;
    let potion = id("ITEM_POTION");
    let start = s.hf.fed();
    let mut free_run = 0;
    // Set once B has left the top menu after the withdraw (`Task_PlayerPcTurnOff` runs the shut-down
    // script, `player_pc.c:257-264`); only then is a free-looking player really out of the PC.
    let mut closed = false;
    loop {
        let got = super::ram::Ram::new(&s.obs).count(s.hf.rec.emu(), potion) > 0;
        let menu = [
            "Task_TopMenuHandleInput",
            "Task_TopMenu_ItemStorageSubmenu_HandleInput",
            "Task_ItemPcMain",
            "Task_ItemPcSubmenuRun",
            "Task_ItemPcHandleWithdrawMultiple",
            "Task_ItemPcWaitButtonAndFinishWithdrawMultiple",
        ]
        .iter()
        .any(|t| task(s, t));
        // Free for a while with no PC menu up: the PC's field menus leave the player looking free
        // (no script lock while they run), and a later `settle` A there would reopen the empty PC.
        // Without `closed` seen (the B presses can pass the top menu between two samples: seeds 11 and
        // 31 of 2026-11-27 pressed B in the overworld until the timeout), a longer free run is the answer.
        if got && !menu && super::prims::is_free(s) {
            free_run += 1;
            if free_run >= if closed { 20 } else { 90 } {
                break;
            }
            s.hf.step(0)?;
            continue;
        }
        free_run = 0;
        if s.hf.fed() - start > 4000 {
            return Err(PlayError::Death("soft-lock: bedroom PC".into()));
        }
        if !menu && !s.obs.field_controls_locked(s.hf.rec.emu()) && !got {
            // Between screens (fades): wait.
            s.hf.step(0)?;
            continue;
        }
        if super::prims::fade_active(s) {
            s.hf.step(0)?;
            continue;
        }
        if got && task(s, "Task_TopMenuHandleInput") {
            closed = true;
        }
        if got && closed && !menu && !s.obs.field_controls_locked(s.hf.rec.emu()) {
            s.hf.step(0)?;
            continue;
        }
        s.hf.press(if got { keys::B } else { keys::A })?;
        s.hf.idle(6)?;
    }
    let frames = s.frame() - f0;
    s.event(
        "decision",
        format!("bedroom PC: withdrew the Potion ({frames} frames; plan early_potions bedroom_pc)"),
        json!({"potions": 1, "frames": frames, "pickup": "bedroom_pc"}),
    );
    Ok(())
}

fn bedroom_to_ball(s: &mut Session) -> PResult<()> {
    // `options_save`: the cartridge's save already holds Fast / Off / Set, and New Game keeps them
    // (`new_game.c:107-150` never calls `SetDefaultOptions`), so the bedroom trip is skipped.
    if !s.plan.params.options_save {
        options(s)?;
    }
    if early_potion(s, "bedroom_pc") {
        bedroom_pc_potion(s)?;
    }
    go_map(s, PALLET, &Opts::default())?;
    let g = s.graph();
    let (pallet, lab) = (g.id(PALLET), g.id(LAB));
    // The lab door is not a way in yet (the planner must aim at the trigger, not the door).
    let o = Opts {
        avoid: vec![LAB],
        ..Opts::default()
    };
    go_to(
        s,
        "Oak's trigger",
        &move |n: &Node| n.0 == lab || (n.0 == pallet && n.1 == 12 && n.2 == 1),
        &o,
    )?;
    settle(s)?;
    if here(s).map(|n| n.0) != Some(lab) {
        return Err(PlayError::Fatal(
            "Oak's scene did not take the player to the lab".into(),
        ));
    }
    let scene = names().id("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB");
    if s.obs.var(s.hf.rec.emu(), scene) != Some(2) {
        return Err(PlayError::Fatal(
            "lab scene var is not 2 after Oak's scene".into(),
        ));
    }
    // Two tiles below the ball, then one step up by hand: the walker's `settle` mashes A whenever
    // the player is not free, and an A facing the ball runs its script at an untimed frame.
    go(s, LAB, BALL.0, BALL.1 + 2, &Opts::default())?;
    let lab_id = s.graph().id(LAB);
    for _ in 0..4 {
        if here(s) == Some((lab_id, BALL.0, BALL.1 + 1)) {
            break;
        }
        wait_until(s, "free below the ball", 120, super::prims::is_free)?;
        s.hf.late()?;
        for _ in 0..24 {
            if here(s) == Some((lab_id, BALL.0, BALL.1 + 1)) {
                break;
            }
            s.hf.step(keys::UP)?;
        }
    }
    wait_until(s, "free facing the ball", 120, super::prims::is_free)?;
    let facing = super::ram::Ram::new(&s.obs).player_facing(s.hf.rec.emu());
    if here(s) != Some((lab_id, BALL.0, BALL.1 + 1)) || facing != 2 {
        return Err(PlayError::Death(format!(
            "soft-lock: not facing the ball ({:?}, facing {facing})",
            here(s)
        )));
    }
    Ok(())
}

/// The ball script from the player facing the Squirtle ball, with the decisive presses timed:
/// A on the ball at the current frame, the YES (a human press), then the A that dismisses "This
/// POKéMON is really energetic!" exactly `d` frames after the ball press; `givemon` follows it
/// (`PalletTown_ProfessorOaksLab/scripts.inc` `ChoseStarter`). Then B through the nickname prompt
/// (NO) and the rival's pick, to lab scene var 3. Returns the dismiss frame.
/// The ball press (at the current frame) through the YES; returns the ball press frame.
fn ball_to_yes(s: &mut Session) -> PResult<u64> {
    wait_until(s, "free facing the ball", 120, super::prims::is_free)?;
    let f0 = s.frame();
    s.hf.tap(keys::A)?;
    // Oak's "Hm! SQUIRTLE is your choice..." page needs an A; the question then prints and opens
    // the yes/no by itself (MSGBOX_YESNO). One press per page and a pause after it: a mashed A on
    // the frame the box opens answers it and runs on into the next text.
    let mut ok = false;
    for _ in 0..12 {
        for _ in 0..50 {
            if super::menu::yesno_up(s) {
                ok = true;
                break;
            }
            s.hf.step(0)?;
        }
        if ok {
            break;
        }
        s.hf.press(keys::A)?;
    }
    if !ok {
        return Err(PlayError::Death("soft-lock: no starter yes/no".into()));
    }
    s.hf.idle(4)?;
    s.hf.press(keys::A)?;
    Ok(f0)
}

fn ball_sequence(s: &mut Session, d: u64) -> PResult<u64> {
    let f0 = ball_to_yes(s)?;
    let target = f0 + d;
    if s.frame() >= target {
        return Err(PlayError::Fatal(format!(
            "ball dismiss target {d} too early ({} frames used)",
            s.frame() - f0
        )));
    }
    while s.frame() < target {
        s.hf.step(0)?;
    }
    s.hf.tap(keys::A)?;
    let obs = s.obs.clone();
    wait_until(s, "the starter in the party", 300, |s| {
        obs.party_count(s.hf.rec.emu()) == 1
    })?;
    let scene = names().id("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB");
    s.hf.human_mash_until("the rival's pick", keys::B, 4000, |e| {
        obs.var(e, scene) == Some(3) && obs.player_can_step(e)
    })?;
    Ok(target)
}

/// Frames from the ball press to the YES on this branch (the human's own procedure); the dismiss
/// target leaves 90 frames over it for his late presses and the "really energetic" text to print.
fn yes_elapsed(s: &mut Session) -> PResult<u64> {
    let f0 = ball_to_yes(s)?;
    Ok(s.frame() - f0)
}

/// The human's ball table on one branch (facing the ball at `at`): `gRngValue` before each frame
/// of a wait up to [`BALL_JMAX`], the dismiss delay `d`, and the number of LCG steps `k` from the
/// ball press to `CreateBoxMon` (fitted on one press). Returns the smallest wait whose genome
/// meets the plan's tier, checked by playing it.
struct BallTable {
    d: u64,
    k: u32,
    rng: Vec<u32>,
}

fn ball_table(s: &mut Session, at: &Snap) -> PResult<BallTable> {
    restore(s, at)?;
    let d = yes_elapsed(s)? + 90;
    restore(s, at)?;
    let mut rng = Vec::with_capacity(BALL_JMAX + 1);
    rng.push(rng_value(s));
    for _ in 0..BALL_JMAX {
        s.hf.step(0)?;
        rng.push(rng_value(s));
    }
    restore(s, at)?;
    ball_sequence(s, d)?;
    let (pid, _, _) = starter_genome(s);
    let mut x = rng[0];
    let mut k = None;
    for i in 0..6000u32 {
        if genome_from(x).0 == pid {
            k = Some(i);
            break;
        }
        x = lcg(x);
    }
    restore(s, at)?;
    let k = k.ok_or("ball table: the created PID is not on the LCG within 6000 steps")?;
    Ok(BallTable { d, k, rng })
}

impl BallTable {
    fn genome(&self, j: usize) -> (u32, [u32; 6], u8) {
        let mut x = self.rng[j];
        for _ in 0..self.k {
            x = lcg(x);
        }
        genome_from(x)
    }
}

/// One played branch from the title snapshot: title press at `title_d`, New Game, Oak's speech
/// to the player naming screen taking input. Returns (wild state, New Game frame).
fn title_to_naming(s: &mut Session, title: &Snap, title_d: usize, key: u64) -> PResult<(u32, u64)> {
    restore(s, title)?;
    s.hf.rekey(key);
    let wild = title_press(s, title_d)?;
    let ng = new_game(s)?;
    intro_to_naming(s)?;
    Ok((wild, ng))
}

/// From the naming screen: the names (player OK at `naming_n`), the bedroom, the walk to the ball.
fn naming_to_ball(s: &mut Session, naming_n: usize, key: u64, rival_len: u64) -> PResult<()> {
    s.hf.rekey(key);
    player_name(s, naming_n)?;
    rival_name(s, rival_len)?;
    intro_to_bedroom(s)?;
    bedroom_to_ball(s)
}

/// The first ball wait of the table whose starter meets the tier, checked on the emulator (an NPC
/// draw on the press frame would shift the prediction).
fn first_good_wait(
    s: &mut Session,
    at_ball: &Snap,
    table: &BallTable,
    mp: &crate::manip::ManipParams,
    limit: usize,
) -> PResult<Option<usize>> {
    for j in 0..=limit.min(BALL_JMAX) {
        let (_, ivs, nat) = table.genome(j);
        if crate::manip::qualifies(mp, &ivs, nat) {
            restore(s, at_ball)?;
            s.hf.idle(j)?;
            ball_sequence(s, table.d)?;
            let (_, ivs2, nat2) = starter_genome(s);
            if crate::manip::qualifies(mp, &ivs2, nat2) {
                return Ok(Some(j));
            }
        }
    }
    Ok(None)
}

/// A press the human aims at a frame lands on it with the plan's per-press probability
/// (`ManipParams::press_p`, `manip.rs`), otherwise one frame early or late.
fn press_error(s: &mut Session, p: f64) -> i64 {
    let u = s.hf.below(1_000_000) as f64 / 1e6;
    if u < p {
        0
    } else if s.hf.below(2) == 0 {
        -1
    } else {
        1
    }
}

/// Write the wild-encounter LCG state (`sWildEncounterData.rngState`, `decompiled/src/wild_encounter.c:
/// 661-671`): the playbook's hardware seed, which mGBA's title timer cannot produce (DESIGN.md
/// assumption 1; `human-run/video-analysis/main97-target-frame.md`).
pub fn poke_wild_seed(s: &mut Session, seed: u32) {
    let a = s.sym("sWildEncounterData");
    let bytes = seed.to_le_bytes();
    for (i, b) in bytes.iter().enumerate() {
        s.hf.rec.emu().write8(a + i as u32, *b);
    }
    // `nums.poke` is what a replay from power-on reapplies (`frlg_route::replay`): without it the
    // video and `play-verify` desync from this frame on.
    s.event(
        "playbook",
        format!("wild seed written: {seed} (setup; mGBA cannot reach it from the title press)"),
        json!({"wild_seed": seed, "poke": {"addr": a, "bytes": bytes}}),
    );
}

/// Walk a poisoned lead back and forth on the spot until its HP is at most `target` (field poison,
/// 1 HP per 4 steps, `decompiled/src/field_poison.c:93-115`; playbook `poison_walk`).
pub fn poison_walk(s: &mut Session, target: i32) -> PResult<()> {
    let poisoned = |s: &mut Session| {
        super::ram::Ram::new(&s.obs)
            .party(s.hf.rec.emu())
            .first()
            .is_some_and(|m| m.status & STATUS_POISON != 0)
    };
    let hp_now = |s: &mut Session| super::ram::Ram::new(&s.obs).party(s.hf.rec.emu())[0].hp as i32;
    let hp0 = hp_now(s);
    if !poisoned(s) || hp0 <= target {
        return Ok(());
    }
    let f0 = s.frame();
    let start = here(s).ok_or("no position")?;
    let g = s.graph();
    let m = &g.maps[&start.0];
    let map = m.name.clone();
    let nb = [(0, 1), (0, -1), (1, 0), (-1, 0)]
        .iter()
        .map(|&(dx, dy)| (start.1 + dx, start.2 + dy))
        .find(|&(x, y)| {
            m.tile(x, y)
                .is_some_and(|t| t.collision == 0 && !super::walk::is_warp_tile(t.behavior))
        })
        .ok_or("poison_walk: no free tile to pace on")?;
    let mut steps = 0;
    while hp_now(s) > target && poisoned(s) && steps <= 400 {
        let (x, y) = if steps % 2 == 0 {
            nb
        } else {
            (start.1, start.2)
        };
        go(s, &map, x, y, &Opts::default())?;
        steps += 1;
    }
    let hp1 = hp_now(s);
    let frames = s.frame() - f0;
    s.event(
        "playbook",
        format!(
            "poison walk {hp0} -> {hp1} HP (target {target}) in {steps} steps, {frames} frames"
        ),
        json!({"hp_from": hp0, "hp_to": hp1, "target": target, "steps": steps, "frames": frames}),
    );
    Ok(())
}

/// Power-on to the starter in the party and the rival's pick (lab scene var 3): the reset loop of
/// `manip.rs` played on the emulator. Each attempt: boot to the title; the human's title table
/// (first quiet seed); his ball table for that title frame and the fixed naming frame (one dial,
/// `manip.dials` 1; the naming frame is a dial too with `dials` 2); then the attempt as his three
/// presses land (each off by one frame with probability `1 - p_hit`). A title press that lands on a
/// seed that is not quiet is reset at once; any other miss shows at the stats screen. Resets and
/// their off-timer time are counted; only the kept attempt is in the log.
fn starter(s: &mut Session) -> PResult<()> {
    let mut mp = s.plan.params.manip.clone();
    let manip = s.plan.params.starter_model == "manip";
    // Playbook mode: the setup's starter target, and the setup's wild seed written at the title exit
    // (DESIGN.md assumption 1) instead of a quiet-seed scan.
    let pb_seed = s.pb.as_ref().map(|r| r.pb.setup.wild_seed);
    if let Some(r) = s.pb.as_ref() {
        let t = &r.pb.setup.starter;
        mp.natures = t.natures.clone();
        [
            mp.min_hp, mp.min_atk, mp.min_def, mp.min_spe, mp.min_spa, mp.min_spd,
        ] = t.min_iv;
        mp.quiet_max_hits = 0;
        // The TID procedure: no naming dial (the ID is whatever the naming screen gives), one ball
        // table, the ball-press hit probability of the setup.
        mp.dials = 1;
        if let Some(&p) = r.pb.params.get("ball_hit") {
            mp.p_hit = p;
        }
    }
    // The dead-ID window: (frame_hi - frame_lo) stream indices at about 1.07 per frame
    // (`video-analysis/main97-tid-starter.md` 4).
    let pb_window = s.pb.as_ref().and_then(|r| {
        let t = &r.pb.setup.starter;
        (t.frame_hi > t.frame_lo).then(|| ((t.frame_hi - t.frame_lo) as f64 / 1.07) as usize)
    });
    let p_hit = mp.press_p();
    let rival_len = s.plan.params.rival_name_len as u64;
    let window = mp.quiet_window.min(60);
    let base_key = ((s.stage as u64) << 32) | 0x5000_0000;
    let start = snap(s)?;
    let mut resets = 0u32;
    let mut off_frames = 0u64;
    let mut quiet_resets = 0u32;
    let mut why: Vec<String> = vec![];
    for attempt in 0..400u64 {
        restore(s, &start)?;
        s.hf.rekey(base_key + attempt);
        let errs = [
            press_error(s, p_hit),
            press_error(s, p_hit),
            press_error(s, p_hit),
        ];
        boot_to_title(s)?;
        let title = snap(s)?;
        let Some((d_star, _, hits)) = scan_title(
            s,
            &title,
            TITLE_FROM,
            mp.quiet_wait_cap as usize,
            window,
            if manip { mp.quiet_max_hits } else { 0 },
        )?
        else {
            // No quiet frame before the attract screen: a full reboot, off the timer.
            off_frames += (s.frame() + mp.quiet_wait_cap as u64) + (mp.s_reset * FPS) as u64;
            resets += 1;
            why.push("no quiet title frame".into());
            eprintln!("starter attempt {attempt}: reset, {}", why.last().unwrap());
            continue;
        };
        let key = base_key + 0x100_0000 + attempt;
        let key2 = base_key + 0x200_0000 + attempt;
        // The intended branch: every press on its frame. The naming frame is a dial with
        // `manip.dials` 2 (the cheapest naming idle + ball wait, doc 4.2), fixed with 1.
        eprintln!(
            "starter attempt {attempt}: intended: title_to_naming at frame {}",
            s.frame()
        );
        title_to_naming(s, &title, d_star, key)?;
        if let Some(seed) = pb_seed {
            poke_wild_seed(s, seed);
        }
        let at_naming = snap(s)?;
        let n_max = if mp.dials >= 2 { 240 } else { 0 };
        let mut best: Option<(usize, usize, u64)> = None; // (naming idle, ball wait, dismiss)
        for dn in 0..=n_max {
            if best.is_some_and(|b| dn >= b.0 + b.1) {
                break;
            }
            restore(s, &at_naming)?;
            eprintln!(
                "starter attempt {attempt}: intended: naming_to_ball at frame {}",
                s.frame()
            );
            naming_to_ball(s, NAMING_N0 + dn, key2, rival_len)?;
            if !manip {
                // No manip: the dismiss is just a human press (150 frames covers the text).
                best = Some((dn, 0, 150));
                break;
            }
            let at_ball = snap(s)?;
            eprintln!(
                "starter attempt {attempt}: ball_table at frame {}",
                s.frame()
            );
            let table = ball_table(s, &at_ball)?;
            let limit = best.map_or(pb_window.unwrap_or(BALL_JMAX), |b| b.0 + b.1 - dn);
            eprintln!(
                "starter attempt {attempt}: first_good_wait at frame {}",
                s.frame()
            );
            if let Some(j) = first_good_wait(s, &at_ball, &table, &mp, limit)? {
                if best.is_none_or(|b| dn + j < b.0 + b.1) {
                    best = Some((dn, j, table.d));
                }
            }
        }
        let Some((dn_star, j_star, dismiss)) = best else {
            off_frames += s.frame() + (mp.s_reset * FPS) as u64;
            resets += 1;
            why.push("no table wait".into());
            eprintln!("starter attempt {attempt}: reset, {}", why.last().unwrap());
            continue;
        };
        // The attempt as played: the presses land where they land.
        let title_d = (d_star as i64 + errs[0]).max(0) as usize;
        let naming_n = ((NAMING_N0 + dn_star) as i64 + errs[1]).max(0) as usize;
        let j = (j_star as i64 + errs[2]).max(0) as usize;
        let (mut wild, ng) = title_to_naming(s, &title, title_d, key)?;
        if let Some(seed) = pb_seed {
            poke_wild_seed(s, seed);
            wild = seed;
        }
        eprintln!(
            "starter attempt {attempt}: actual: naming_to_ball at frame {}",
            s.frame()
        );
        naming_to_ball(s, naming_n, key2, rival_len)?;
        let h_real = wild_hits(wild, window, 14);
        let quiet = !manip || mp.quiet_max_hits == 0 || h_real <= mp.quiet_max_hits;
        if !quiet {
            // The timer program shows the late/early title press (doc 4.2, assumed): reset now.
            off_frames += ng + (mp.s_reset * FPS) as u64;
            resets += 1;
            quiet_resets += 1;
            why.push(format!(
                "title press {:+}: seed not quiet ({h_real} hits)",
                errs[0]
            ));
            eprintln!("starter attempt {attempt}: reset, {}", why.last().unwrap());
            continue;
        }
        eprintln!(
            "starter attempt {attempt}: actual: ball wait at frame {}",
            s.frame()
        );
        s.hf.idle(j)?;
        ball_sequence(s, dismiss)?;
        let (pid, ivs, nat) = starter_genome(s);
        let ok = !manip || crate::manip::qualifies(&mp, &ivs, nat);
        if !ok {
            off_frames += s.frame() + (mp.s_reset * FPS) as u64;
            resets += 1;
            why.push(format!(
                "presses {errs:?}: {} IVs {ivs:?} not in the tier",
                frlg_mon::stats::NATURE_NAMES[nat as usize]
            ));
            eprintln!("starter attempt {attempt}: reset, {}", why.last().unwrap());
            continue;
        }
        let nature = frlg_mon::stats::NATURE_NAMES[nat as usize];
        let off_s = off_frames as f64 / FPS + ng as f64 / FPS;
        // The review video's starter box reads `nums.starter` (`frlg_route::overlay`).
        let starter_species =
            s.pb.as_ref()
                .map_or("SPECIES_SQUIRTLE".to_string(), |r| r.pb.starter.clone());
        s.event(
            "decision",
            format!(
                "starter accepted after {resets} reset(s) (~{off_s:.0}s off-timer): squirtle {nature}, \
                 IVs hp{} atk{} def{} spe{} spa{} spd{}; title +{title_d}f (quiet seed, {h_real} hits \
                 in {window} rolls), ball wait {j}f",
                ivs[0], ivs[1], ivs[2], ivs[3], ivs[4], ivs[5]
            ),
            json!({"starter": starter_species, "off_timer": off_s,
                   "resets": resets, "quiet_resets": quiet_resets, "off_timer_s": off_s,
                   "off_timer_model_s_reset": mp.s_reset, "attempt": attempt,
                   "press_errors": errs, "p_hit": p_hit, "title_d": title_d, "title_target": d_star,
                   "table_hits": hits, "wild_hits": h_real, "naming_n": naming_n, "naming_target": NAMING_N0 + dn_star, "dials": mp.dials, "ball_wait": j,
                   "ball_target": j_star, "pid": pid, "nature": nature, "ivs": ivs,
                   "ball_wait_s": j as f64 / FPS, "resets_why": why, "rival_name_len": rival_len}),
        );
        return Ok(());
    }
    Err(PlayError::Fatal(
        "no qualifying starter in 400 attempts".into(),
    ))
}

// ------------------------------------------------------------------------------------------------
// Lab to the Route 4 Center.

const ROUTE1: &str = "MAP_ROUTE1";
const VIRIDIAN: &str = "MAP_VIRIDIAN_CITY";
const FOREST: &str = "MAP_VIRIDIAN_FOREST";
const PEWTER: &str = "MAP_PEWTER_CITY";
const GYM: &str = "MAP_PEWTER_CITY_GYM";

fn flag(s: &mut Session, name: &str) -> bool {
    let f = names().id(name);
    s.obs.flag(s.hf.rec.emu(), f).unwrap_or(false)
}

fn var(s: &mut Session, name: &str) -> u16 {
    let v = names().id(name);
    s.obs.var(s.hf.rec.emu(), v).unwrap_or(0)
}

fn have(s: &mut Session, item: &str) -> u16 {
    super::ram::Ram::new(&s.obs).count(s.hf.rec.emu(), id(item))
}

/// The early Potion pickups the plan takes (`early_potions`: `bedroom_pc`, `route1_clerk`,
/// `forest_hidden`; review item 9).
fn early_potion(s: &Session, name: &str) -> bool {
    s.plan.params.early_potions.iter().any(|p| p == name)
}

/// A starter that faints is a dead branch (review item 10): it takes no exp and forces a Center.
fn starter_alive(s: &mut Session, what: &str) -> PResult<()> {
    let party = super::ram::Ram::new(&s.obs).party(s.hf.rec.emu());
    match party.first() {
        Some(m) if m.hp > 0 => Ok(()),
        _ => Err(PlayError::Death(format!("the starter fainted ({what})"))),
    }
}

/// Before a trainer fight: the simulator's pre-fight heal rule (`sim::entry_heal_floor` in the
/// Torrent phase or for `entry` fights, else `preheal_below` -> 0.85), applied with Potions from
/// the bag on the starter (party slot 0).
fn preheal(s: &mut Session, seg: &str, trainer: &str) -> PResult<()> {
    if s.pb.is_some() {
        return super::pbook::pre_fight(s, trainer);
    }
    let dex = s.plan.dex;
    let fight = dex.fight(trainer);
    let foes: Vec<crate::battle::Mon> = fight
        .full
        .iter()
        .map(|m| crate::battle::enemy_mon(dex, m))
        .collect();
    let ram = super::battle_ram::BattleRam::new(s.obs.symbols())?;
    let party = ram.player_party(s.hf.rec.emu());
    let Some(raw) = party.first().cloned() else {
        return Ok(());
    };
    let badges = super::battle_ram::badges(&s.obs, s.hf.rec.emu());
    let Some(me) = super::battle::sim_party_mon(dex, &raw, badges, true, 0) else {
        return Ok(());
    };
    let cfg = s.ctx.tactics.get(seg).cloned().unwrap_or_default();
    let seg_i = s.plan.segs.iter().position(|g| g.name == seg).unwrap_or(0);
    let in_torrent = crate::sim::in_torrent_phase(&s.ctx, seg_i, false);
    let (hp, max) = (raw.hp as i32, raw.max_hp as i32);
    // A poisoned carry loses max/8 a turn in battle (`ENDTURN_POISON`, `battle_util.c:805-806`): two
    // turns of it on top of the floor (r2k-s41 met Greg poisoned at 3/39 with "floor 7, no heal").
    let poison_turns = if raw.status & STATUS_POISON != 0 {
        2 * (max / 8).max(1)
    } else {
        0
    };
    let target = poison_turns
        + if cfg.entry || in_torrent {
            crate::sim::entry_heal_floor(&s.ctx, cfg.entry, dex, &me, &foes)
        } else if (hp as f64) < s.plan.params.preheal_below * max as f64 && !cfg.torrent {
            (0.85 * max as f64).ceil() as i32
        } else {
            0
        };
    let potions = have(s, "ITEM_POTION");
    let need = if hp < target {
        (target - hp + 19) / 20
    } else {
        0
    };
    s.event(
        "decision",
        format!(
            "before {seg}: starter {hp}/{max} HP, pre-fight floor {target} ({}): {}",
            if cfg.entry || in_torrent {
                "Torrent phase: foes' best hit x torrent_hits + 1"
            } else {
                "preheal_below"
            },
            if need == 0 {
                "no heal".to_string()
            } else {
                format!(
                    "{} Potion(s), {potions} in the bag",
                    need.min(potions as i32)
                )
            }
        ),
        json!({"seg": seg, "trainer": trainer, "hp": hp, "max_hp": max, "floor": target,
               "uses": need, "potions": potions, "torrent": in_torrent}),
    );
    for _ in 0..need.min(potions as i32) {
        super::shop::use_item_on(s, "ITEM_POTION", 0)?;
    }
    // Short of Potions in Pewter (the first poison spent the Antidote, a second one walked the carry down:
    // 2026-11-27 r2d-s31 met Liam at 4/28 HP poisoned, ~25 dead branches): the human heals at the Pewter
    // Center (`PewterCity_PokemonCenter_1F`) rather than lose the run. Off the plan (no Center before
    // Brock, review item 12), so logged as model-vs-actual.
    if need > potions as i32 && matches!(seg, "pewter-gym-trainer" | "brock") {
        let hp1 = ram.player_party(s.hf.rec.emu())[0].hp;
        s.event(
            "model-vs-actual",
            format!(
                "before {seg}: starter {hp1}/{max} HP below the floor {target} with no Potion left: \
                 Pewter Center heal (not in the plan)"
            ),
            json!({"seg": seg, "hp": hp1, "floor": target}),
        );
        super::legs::center_heal(s, "MAP_PEWTER_CITY_POKEMON_CENTER_1F")?;
    }
    Ok(())
}

/// The rival's lab party: `TRAINER_RIVAL_OAKS_LAB_<his starter>` (he takes the one strong against
/// ours, `PalletTown_ProfessorOaksLab/scripts.inc` `RivalPicksStarter`).
fn rival_lab_trainer(s: &Session) -> &'static str {
    match s.plan.params.starter.as_str() {
        "bulbasaur" => "TRAINER_RIVAL_OAKS_LAB_CHARMANDER",
        "charmander" => "TRAINER_RIVAL_OAKS_LAB_SQUIRTLE",
        _ => "TRAINER_RIVAL_OAKS_LAB_BULBASAUR",
    }
}

/// `rival-lab`: walk out; the rival's trigger row (y 8, `PalletTown_ProfessorOaksLab/map.json`
/// coord_events, scene var 3) starts the fight; his exit scene; out the door (`exit-lab`).
fn rival_lab(s: &mut Session) -> PResult<()> {
    s.carry_faint_dead = true;
    let tr = rival_lab_trainer(s);
    preheal(s, "rival-lab", tr)?;
    s.seg = "rival-lab".into();
    go_map(s, PALLET, &Opts::default())?;
    starter_alive(s, "rival 1")?;
    if var(s, "VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB") < 4 {
        return Err(PlayError::Fatal(
            "out of the lab without the rival fight".into(),
        ));
    }
    s.event("split", "rival 1 beaten", json!({"seg": "rival-lab"}));
    Ok(())
}

/// `to-viridian` with the Route 1 clerk's free Potion (`Route1/scripts.inc:4-22`,
/// `FLAG_GOT_POTION_ON_ROUTE_1`; object 1 of `Route1/map.json`, wandering up/down at (6, 28)).
fn to_viridian(s: &mut Session) -> PResult<()> {
    s.carry_faint_dead = true;
    s.seg = "to-viridian".into();
    if early_potion(s, "route1_clerk") {
        let f0 = s.frame();
        super::legs::talk_to(s, ROUTE1, 1)?;
        settle(s)?;
        let got = flag(s, "FLAG_GOT_POTION_ON_ROUTE_1");
        let n = have(s, "ITEM_POTION");
        let frames = s.frame() - f0;
        s.event(
            "decision",
            format!(
                "Route 1 clerk: sample Potion {} ({frames} frames from the lab door, walk included)",
                if got { "taken" } else { "NOT taken" }
            ),
            json!({"potions": n, "got": got, "frames": frames, "pickup": "route1_clerk"}),
        );
    }
    s.seg = "route1-encounters".into();
    go_map(s, VIRIDIAN, &Opts::default())?;
    starter_alive(s, "Route 1")?;
    s.event("split", "Viridian reached", json!({}));
    Ok(())
}

/// `parcel`: entering the Viridian mart plays the parcel scene (`ViridianCity_Mart/scripts.inc`,
/// `VAR_MAP_SCENE_VIRIDIAN_CITY_MART` 1, `ITEM_OAKS_PARCEL`); then back out.
fn parcel(s: &mut Session) -> PResult<()> {
    s.carry_faint_dead = true;
    s.seg = "parcel".into();
    go_map(s, "MAP_VIRIDIAN_CITY_MART", &Opts::default())?;
    settle(s)?;
    if have(s, "ITEM_OAKS_PARCEL") == 0 {
        return Err(PlayError::Fatal("no parcel after the mart scene".into()));
    }
    go_map(s, VIRIDIAN, &Opts::default())?;
    Ok(())
}

/// `deliver`: back to the lab, talk to Oak (object 4 of the lab): the Pokédex and five Poké Balls
/// (`PalletTown_ProfessorOaksLab/scripts.inc` delivery scene, sets
/// `VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN` 1).
fn deliver(s: &mut Session) -> PResult<()> {
    s.carry_faint_dead = true;
    s.seg = "deliver".into();
    super::legs::talk_to(s, LAB, 4)?;
    settle(s)?;
    if var(s, "VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN") != 1 {
        return Err(PlayError::Fatal("parcel not delivered".into()));
    }
    let balls = super::dex::ball_count(s);
    s.event("split", "Pokedex delivered", json!({"balls": balls}));
    Ok(())
}

/// `tutorial`: north through Viridian; the old man's catching demo fires on the road north
/// ((20, 8) / (22, 8), `ViridianCity/map.json` coord_events, var 1) and ends with his var at 2
/// (`ViridianCity/scripts.inc:234`), which opens the road to Route 2.
fn tutorial(s: &mut Session) -> PResult<()> {
    s.carry_faint_dead = true;
    s.seg = "tutorial".into();
    // Playbook route choice `viridian-center` (section route1): after the seed's one Route 1
    // encounter, heal at the Viridian Center, whose door (26, 26) is beside the road north
    // (`decompiled/data/maps/ViridianCity/map.json` warp_events), before the old man's demo.
    let center = match s.pb.as_ref() {
        Some(r) => r
            .section()
            .is_some_and(|sec| sec.branches.iter().any(|b| b.name == "viridian-center")),
        None => false,
    };
    if center {
        go_map(s, "MAP_VIRIDIAN_CITY", &Opts::default())?;
        let o = super::pbook::field_obs(s);
        let heal = s.pb.as_ref().is_some_and(|r| {
            r.section()
                .is_some_and(|sec| r.engine().branch(sec, "viridian-center", &o))
        });
        if heal {
            super::legs::center_heal(s, "MAP_VIRIDIAN_CITY_POKEMON_CENTER_1F")?;
        }
    }
    go_map(s, "MAP_ROUTE2", &Opts::default())?;
    if var(s, "VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN") < 2 {
        return Err(PlayError::Fatal("on Route 2 without the tutorial".into()));
    }
    s.event("split", "tutorial done, road north open", json!({}));
    Ok(())
}

/// `to-forest`, `route2-encounters`, `forest`, `forest-encounters`, `forest-trainers`: Route 2's
/// west side into Viridian Forest, Bug Catcher Sammy (object 5, (7, 22), facing left, sight 4:
/// the forced fight of the plan's `forest-trainers`), the hidden Potion at (3, 22)
/// (`ViridianForest/map.json` bg_events, `FLAG_HIDDEN_ITEM_VIRIDIAN_FOREST_POTION`), and out of the
/// north exit.
fn forest(s: &mut Session) -> PResult<()> {
    s.carry_faint_dead = true;
    s.seg = "route2-encounters".into();
    go_map(s, FOREST, &Opts::default())?;
    s.seg = "forest-encounters".into();
    // PLAN `early_torrent.cure`: the Antidote for the steered carry is the forest's hidden one at
    // (28, 57) (`ViridianForest/map.json` bg_events, `FLAG_HIDDEN_ITEM_VIRIDIAN_FOREST_ANTIDOTE`), a
    // few tiles from the south entrance; picked up on the way in (poison is not known yet).
    // Playbook `forest_potion_ball2`: the item ball at (49, 60), 20 tiles east of the south entrance
    // (`ViridianForest/map.json` object 11, `ViridianForest_EventScript_ItemPotion2`,
    // `FLAG_HIDE_VIRIDIAN_FOREST_POTION_2`): a Potion before Sammy, where no mart can sell one.
    pb_pickup(
        s,
        "forest_potion_ball2",
        FOREST,
        (49, 60),
        "FLAG_HIDE_VIRIDIAN_FOREST_POTION_2",
        "ITEM_POTION",
    )?;
    let et = s.plan.params.early_torrent.clone();
    if et.cure && !et.fight.is_empty() && !flag(s, "FLAG_HIDDEN_ITEM_VIRIDIAN_FOREST_ANTIDOTE") {
        let f0 = s.frame();
        go_face(s, FOREST, 28, 57, &Opts::default())?;
        s.hf.press(keys::A)?;
        settle(s)?;
        let got = flag(s, "FLAG_HIDDEN_ITEM_VIRIDIAN_FOREST_ANTIDOTE");
        let frames = s.frame() - f0;
        s.event(
            "decision",
            format!(
                "Forest hidden Antidote at (28, 57): {} ({frames} frames from the entrance; plan early_torrent.cure)",
                if got { "found" } else { "NOT found" }
            ),
            json!({"got": got, "frames": frames, "pickup": "forest_antidote"}),
        );
    }
    // Playbook: an optional trainer of the forest section (Bug Catcher Rick) when its rule says fight.
    pb_optional(s, "TRAINER_BUG_CATCHER_RICK", "forest-trainers")?;
    // Playbook `forest_potion_ball`: the item ball at (21, 34) (`ViridianForest/map.json` object 8,
    // `ViridianForest_EventScript_ItemPotion`, `FLAG_HIDE_VIRIDIAN_FOREST_POTION`) on the way to Sammy.
    pb_pickup(
        s,
        "forest_potion_ball",
        FOREST,
        (21, 34),
        "FLAG_HIDE_VIRIDIAN_FOREST_POTION",
        "ITEM_POTION",
    )?;
    let fid = s.graph().id(FOREST);
    // Up to the west column below Sammy's line; heal by the plan's rule; then talk to him.
    go_to(
        s,
        "the forest's west column",
        &move |n: &Node| n.0 == fid && n.2 <= 26 && n.2 >= 23 && n.1 <= 6,
        &Opts::default(),
    )?;
    preheal(s, "forest-trainers", "TRAINER_BUG_CATCHER_SAMMY")?;
    s.seg = "forest-trainers".into();
    super::legs::talk_to(s, FOREST, 5)?;
    settle(s)?;
    starter_alive(s, "Sammy")?;
    if early_potion(s, "forest_hidden") && !flag(s, "FLAG_HIDDEN_ITEM_VIRIDIAN_FOREST_POTION") {
        let f0 = s.frame();
        go_face(s, FOREST, 3, 22, &Opts::default())?;
        s.hf.press(keys::A)?;
        settle(s)?;
        let got = flag(s, "FLAG_HIDDEN_ITEM_VIRIDIAN_FOREST_POTION");
        let n = have(s, "ITEM_POTION");
        let frames = s.frame() - f0;
        s.event(
            "decision",
            format!(
                "Forest hidden Potion at (3, 22): {} ({frames} frames after Sammy)",
                if got { "found" } else { "NOT found" }
            ),
            json!({"potions": n, "got": got, "frames": frames, "pickup": "forest_hidden"}),
        );
    }
    s.seg = "forest-encounters".into();
    go_map(
        s,
        "MAP_ROUTE2_VIRIDIAN_FOREST_NORTH_ENTRANCE",
        &Opts::default(),
    )?;
    starter_alive(s, "the forest")?;
    Ok(())
}

/// A playbook-listed optional trainer: fought (walked to and talked to) when the engine says so.
pub fn pb_optional(s: &mut Session, trainer: &str, seg: &str) -> PResult<()> {
    let Some(r) = s.pb.as_ref() else {
        return Ok(());
    };
    let (e, sec) = (r.engine(), r.section());
    let Some(sec) = sec else { return Ok(()) };
    if !e.trainer(sec, trainer).is_some_and(|t| t.optional) {
        return Ok(());
    }
    let o = super::pbook::field_obs(s);
    let fight = e.fight_trainer(sec, trainer, &o);
    s.event(
        "playbook",
        format!(
            "optional {trainer}: {}",
            if fight { "fight" } else { "skip" }
        ),
        json!({"trainer": trainer, "fight": fight}),
    );
    if fight {
        super::pbook::pre_fight(s, trainer)?;
        super::early2::fight_trainer(s, trainer, seg, &Opts::default())?;
        starter_alive(s, trainer)?;
    }
    Ok(())
}

/// Playbook mode: a controller switch or count in the playbook's `params` (the Potion budget: pickups,
/// the TM39 sale, the Pewter mart list). `None` outside playbook mode or when the playbook has no such param.
pub fn pb_param(s: &Session, name: &str) -> Option<f64> {
    s.pb.as_ref().and_then(|r| r.pb.params.get(name)).copied()
}

/// Playbook mode: an optional item ball picked up when the playbook's switch `param` is on.
fn pb_pickup(
    s: &mut Session,
    param: &str,
    map: &str,
    at: (i16, i16),
    gone_flag: &str,
    item: &str,
) -> PResult<()> {
    if pb_param(s, param).is_some_and(|v| v > 0.0) {
        super::legs3::pickup(s, map, at.0, at.1, gone_flag, item)?;
    }
    Ok(())
}

/// Playbook mode: the current section lists `trainer` as optional and its rule says skip. The caller
/// drops the fight from the walk's fight list (the walker then keeps out of the trainer's sight, as it
/// does for every trainer not on the list).
pub fn pb_skips(s: &mut Session, trainer: &str) -> bool {
    let Some(r) = s.pb.as_ref() else {
        return false;
    };
    let (e, sec) = (r.engine(), r.section());
    let Some(sec) = sec else { return false };
    if !e.trainer(sec, trainer).is_some_and(|t| t.optional) {
        return false;
    }
    let o = super::pbook::field_obs(s);
    let fight = e.fight_trainer(sec, trainer, &o);
    s.event(
        "playbook",
        format!(
            "optional {trainer}: {}",
            if fight { "fight" } else { "skip" }
        ),
        json!({"trainer": trainer, "fight": fight}),
    );
    !fight
}

/// `to-pewter`: Route 2's north half into Pewter and to the gym door (`PewterCity/map.json` warp
/// (15, 16)); no Center on the way (review item 12).
fn to_pewter(s: &mut Session) -> PResult<()> {
    s.carry_faint_dead = true;
    s.seg = "to-pewter".into();
    go_map(s, GYM, &Opts::default())?;
    Ok(())
}

/// `STATUS1_POISON` / `STATUS1_TOXIC_POISON` (`decompiled/include/constants/battle.h`).
const STATUS_POISON: u32 = (1 << 3) | (1 << 7);

/// PLAN `early_torrent` (review item 11, Main97's Brock line, `STRATEGY.md` 359-370) before `fight`:
/// a poisoned carry walks (back and forth on the spot, field poison 1 HP per 5 steps:
/// `field_control_avatar.c:716-719`, `decompiled/src/field_poison.c`) down to
/// `sim::early_torrent_target` (the top of the Torrent window, never below the foes' best hit after
/// one Withdraw + 1), then drinks the Antidote (`cure`). A carry that is not poisoned enters as it is.
/// Logs the frames of the walk and of the cure for the model's `poison_frames_per_hp` / `cure_frames`.
/// The walker's field-poison guard, between steps of the early stages (`Session::carry_faint_dead`):
/// field poison takes 1 HP per 5 steps and can faint the mon (`DoPoisonFieldEffect`, `hp == 0 || --hp ==
/// 0`, `decompiled/src/field_poison.c:93-115`). Before the `early_torrent` fight the carry may walk poisoned
/// (the plan's resource) but never below the window top `sim::early_torrent_target`, where
/// `steer_into_window` would cure it anyway; elsewhere at 3 HP. Antidote first; with none, a Potion at
/// 6 HP. A carry that fainted on the field is a dead branch (played 2026-11-27: a forest exp fight left the
/// starter poisoned at 4/26 and it fainted on the way to Pewter; Liam then met Weedle).
/// What the guard would do now, without pressing anything: `Some((item, hp, floor))` to act.
pub fn field_guard_due(s: &mut Session) -> PResult<Option<(&'static str, u16, i32)>> {
    let Some(lead) = super::ram::Ram::new(&s.obs)
        .party(s.hf.rec.emu())
        .first()
        .cloned()
    else {
        return Ok(None);
    };
    if lead.hp == 0 && s.carry_faint_dead {
        return Err(PlayError::Death(
            "the starter fainted on the field (field poison): a dead branch before the first Center".into(),
        ));
    }
    // Under the playbook a field faint is a whiteout (the party is the carry, plus at most a
    // Spearow that never fights), and a death resets the attempt (`human-run/PROMPT.md`).
    // Past Misty (`controller_fallback` sections, `playbook/EXTEND.md`) the party is more than the carry
    // and the game whites out only when every mon has fainted (`AllMonsFainted`,
    // `decompiled/src/field_poison.c:76-77`): the old controller's handling applies there.
    let fallback =
        s.pb.as_ref()
            .and_then(|r| r.section())
            .is_none_or(|sec| sec.controller_fallback);
    if lead.hp == 0 && s.pb.is_some() && !fallback {
        return Err(PlayError::Death(
            "the carry fainted on the field (field poison): a whiteout".into(),
        ));
    }
    if lead.status & STATUS_POISON == 0 {
        return Ok(None);
    }
    let et = s.plan.params.early_torrent.clone();
    let pos = |n: &str| s.plan.segs.iter().position(|g| g.name == n);
    let before_fight = matches!((pos(&s.seg), pos(&et.fight)), (Some(a), Some(b)) if a < b);
    // Outside the early stages: in-battle poison takes 1/8 of the max HP a turn (`ENDTURN_POISON`,
    // `decompiled/src/battle_util.c:805-806`), so a carry under a quarter cannot sit through two turns
    // (2026-11-27 r2e-s31: Route 25 entered at 6/65 HP poisoned with no cure, 34 dead branches).
    // The 3-HP floor is the `early_torrent` resource rule, before that fight only; after it (Route 3 on)
    // the usual quarter (r2k-s41: poisoned at 5/37 after Colton, 3/39 into Greg, dead in battle).
    let mut floor = if s.carry_faint_dead && before_fight {
        3
    } else {
        (lead.max_hp as i32 / 4).max(3)
    };
    if lead.hp == 0 {
        return Ok(None);
    }
    if before_fight && et.fight == "brock" {
        let dex = s.plan.dex;
        let foes: Vec<crate::battle::Mon> = dex
            .fight("TRAINER_LEADER_BROCK")
            .full
            .iter()
            .map(|m| crate::battle::enemy_mon(dex, m))
            .collect();
        let ram = super::battle_ram::BattleRam::new(s.obs.symbols())?;
        let raw = ram.player_party(s.hf.rec.emu())[0].clone();
        let badges = super::battle_ram::badges(&s.obs, s.hf.rec.emu());
        if let Some(me) = super::battle::sim_party_mon(dex, &raw, badges, true, 0) {
            floor = floor.max(crate::sim::early_torrent_target(dex, &me, &foes));
        }
    }
    if lead.hp as i32 > floor {
        return Ok(None);
    }
    Ok(if have(s, "ITEM_ANTIDOTE") > 0 {
        Some(("ITEM_ANTIDOTE", lead.hp, floor))
    } else if !s.carry_faint_dead && have(s, "ITEM_FULL_HEAL") > 0 {
        Some(("ITEM_FULL_HEAL", lead.hp, floor))
    } else if lead.hp <= 6 && have(s, "ITEM_POTION") > 0 {
        // 6 HP = 30 steps of field poison: the walker checks between plans, and a held direction can
        // cover several steps (r2k-s41: 14/26 poisoned with 2 Potions at `forest-north`, fainted on the
        // walk to Pewter on every branch with the old 2-HP trigger).
        Some(("ITEM_POTION", lead.hp, floor))
    } else {
        None
    })
}

/// Carry out [`field_guard_due`]'s item (the player stands still).
pub fn field_guard(s: &mut Session, (item, hp, floor): (&'static str, u16, i32)) -> PResult<()> {
    let f0 = s.frame();
    super::shop::use_item_on(s, item, 0)?;
    let frames = s.frame() - f0;
    s.event(
        "decision",
        format!(
            "field poison guard: carry poisoned at {} HP (floor {floor}, seg {}): {item} ({frames} frames)",
            hp, s.seg
        ),
        json!({"hp": hp, "floor": floor, "item": item, "frames": frames, "seg": s.seg}),
    );
    Ok(())
}

fn steer_into_window(s: &mut Session, fight: &str, trainer: &str) -> PResult<()> {
    let et = s.plan.params.early_torrent.clone();
    let poisoned = |s: &mut Session| {
        super::ram::Ram::new(&s.obs)
            .party(s.hf.rec.emu())
            .first()
            .is_some_and(|m| m.status & STATUS_POISON != 0)
    };
    if !poisoned(s) {
        s.event(
            "decision",
            format!("{fight}: carry not poisoned, enters as it is (early_torrent)"),
            json!({"fight": fight, "poisoned": false}),
        );
        return Ok(());
    }
    let dex = s.plan.dex;
    let foes: Vec<crate::battle::Mon> = dex
        .fight(trainer)
        .full
        .iter()
        .map(|m| crate::battle::enemy_mon(dex, m))
        .collect();
    let ram = super::battle_ram::BattleRam::new(s.obs.symbols())?;
    let raw = ram.player_party(s.hf.rec.emu())[0].clone();
    let badges = super::battle_ram::badges(&s.obs, s.hf.rec.emu());
    let me = super::battle::sim_party_mon(dex, &raw, badges, true, 0)
        .ok_or("early_torrent: carry not in the dex")?;
    let target = crate::sim::early_torrent_target(dex, &me, &foes);
    let hp0 = raw.hp as i32;
    let f0 = s.frame();
    if et.steer_poison && hp0 > target {
        let start = here(s).ok_or("no position")?;
        let map = s
            .graph()
            .maps
            .get(&start.0)
            .map(|m| m.name.clone())
            .unwrap_or_default();
        let g = s.graph();
        let m = &g.maps[&start.0];
        let nb = [(0, 1), (0, -1), (1, 0), (-1, 0)]
            .iter()
            .map(|&(dx, dy)| (start.1 + dx, start.2 + dy))
            .find(|&(x, y)| {
                m.tile(x, y)
                    .is_some_and(|t| t.collision == 0 && !super::walk::is_warp_tile(t.behavior))
            })
            .ok_or("early_torrent: no free tile to pace on")?;
        let mut steps = 0;
        loop {
            let hp = super::ram::Ram::new(&s.obs).party(s.hf.rec.emu())[0].hp as i32;
            if hp <= target || !poisoned(s) || steps > 400 {
                break;
            }
            let (x, y) = if steps % 2 == 0 {
                nb
            } else {
                (start.1, start.2)
            };
            go(s, &map, x, y, &Opts::default())?;
            steps += 1;
        }
        let hp1 = super::ram::Ram::new(&s.obs).party(s.hf.rec.emu())[0].hp as i32;
        let frames = s.frame() - f0;
        s.event(
            "decision",
            format!(
                "{fight}: poisoned carry walked {hp0} -> {hp1} HP (target {target}, window top {}) in {steps} steps, {frames} frames",
                me.max_hp / 3
            ),
            json!({"fight": fight, "hp_from": hp0, "hp_to": hp1, "target": target, "steps": steps,
                   "frames": frames, "frames_per_hp": frames as f64 / (hp0 - hp1).max(1) as f64,
                   "plan_key": "early_torrent.steer_poison"}),
        );
    }
    if et.cure && poisoned(s) {
        let f1 = s.frame();
        if have(s, "ITEM_ANTIDOTE") > 0 {
            super::shop::use_item_on(s, "ITEM_ANTIDOTE", 0)?;
            let frames = s.frame() - f1;
            s.event(
                "decision",
                format!("{fight}: Antidote on the carry ({frames} frames)"),
                json!({"fight": fight, "frames": frames, "plan_key": "early_torrent.cure"}),
            );
        } else {
            s.event(
                "model-vs-actual",
                format!("{fight}: carry poisoned in the window but no Antidote in the bag"),
                json!({"fight": fight}),
            );
        }
    }
    Ok(())
}

/// `pewter-gym-trainer` (Camper Liam, object 2 of `PewterCity_Gym/map.json`, forced in the WR
/// order, `route.rs`) and `brock` (object 1); no heal before or in the gym other than the plan's
/// own pre-fight rule (review items 11, 12). The badge and TM39 are Brock's
/// (`PewterCity_Gym/scripts.inc`).
fn brock(s: &mut Session) -> PResult<()> {
    s.carry_faint_dead = true;
    if s.plan.params.route_style == "wr" {
        preheal(s, "pewter-gym-trainer", "TRAINER_CAMPER_LIAM")?;
        s.seg = "pewter-gym-trainer".into();
        super::legs::talk_to(s, GYM, 2)?;
        settle(s)?;
        starter_alive(s, "Liam")?;
    }
    let et = s.plan.params.early_torrent.clone();
    if et.fight == "brock" && s.pb.is_none() {
        steer_into_window(s, "brock", "TRAINER_LEADER_BROCK")?;
    }
    preheal(s, "brock", "TRAINER_LEADER_BROCK")?;
    s.seg = "brock".into();
    super::legs::talk_to(s, GYM, 1)?;
    settle(s)?;
    starter_alive(s, "Brock")?;
    if !flag(s, "FLAG_BADGE01_GET") {
        return Err(PlayError::Fatal("no Boulder Badge after Brock".into()));
    }
    super::legs::split(s, "Brock", "brock")
}

/// Repels the plan's `repel_on` stretches need before the next mart (`ball_shop_from`, Cerulean):
/// one per 100 steps of each listed walking segment (`sim::use_repels`, Repel 100 steps,
/// `decompiled/src/data/items.json`).
fn repels_wanted(s: &Session) -> u16 {
    let p = &s.plan.params;
    let from = s
        .plan
        .segs
        .iter()
        .position(|g| g.name == "brock")
        .unwrap_or(0);
    let to = s
        .plan
        .segs
        .iter()
        .position(|g| g.name == p.ball_shop_from)
        .unwrap_or(s.plan.segs.len());
    let tiles: u32 = s.plan.segs[from..to]
        .iter()
        .filter(|g| p.repel_on.contains(&g.name))
        // Only stretches whose path crosses encounter tiles (review item 14: Route 3's path has
        // no grass, `enc` None in `leg_pewter_cerulean`; the plan's `repel_on` still lists it).
        .map(|g| match &g.kind {
            crate::route::Kind::Walk {
                tiles,
                enc: Some(e),
                ..
            } if e.steps > 0 => *tiles,
            _ => 0,
        })
        .sum();
    // +1: the played Mt. Moon walk (Robby, the Rare Candy ball, Miguel's trigger, the 1F/B1F/B2F
    // ladders) is longer than the model's tiles; r2b-full2 ran out of Repels before B2F's 103
    // encounter tiles with 3 (journal 2026-11-24-20-00-r2b-mid-stages).
    tiles.div_ceil(100) as u16 + 1
}

/// Pewter mart (review item 13): sell TM39 when the plan does (`tm39_sell`, R3 key; the TM is
/// never taught, it sells for 1500: price 3000 in `decompiled/src/data/items.json`, half at
/// `item_menu.c:1933`), buy the Repels for Mt. Moon (none on Route 3/4: no grass on the path, item
/// 14), Potions to the plan's stock for the fights before Cerulean (`fight_tactics` `potions`), and
/// Poké Balls per `pewter_balls` (R3 key, default `early_balls`).
fn pewter_mart(s: &mut Session) -> PResult<()> {
    s.carry_faint_dead = true;
    s.seg = "route3".into();
    let mart = "MAP_PEWTER_CITY_MART";
    // Playbook `tm39_sell` overrides the plan key: Brock's TM39 (price 3000, `decompiled/src/data/items.json`)
    // sells for half (`decompiled/src/item_menu.c:1933`), 1500, at the mart the route enters anyway.
    let sell = pb_param(s, "tm39_sell").map_or(s.plan.params.tm39_sell, |v| v > 0.0);
    if sell && have(s, "ITEM_TM39") > 0 {
        let got = super::shop::sell(s, mart, None, &["ITEM_TM39"])?;
        s.event(
            "decision",
            format!("sold TM39 (Rock Tomb, never taught) for {got}"),
            json!({"money": got, "plan_key": "tm39_sell"}),
        );
    }
    let stock = [
        "route3-trainers",
        "mt-moon-miguel",
        "nugget-bridge-trainers",
        "rival-cerulean",
    ]
    .iter()
    .filter_map(|k| s.ctx.tactics.get(*k).map(|c| c.potions).filter(|&p| p >= 0))
    .max()
    .unwrap_or(3) as u16;
    let balls = s.plan.params.pewter_balls as u16;
    // PLAN `marts` after `brock`: Poke Balls topped up to `poke` (R3d plan 1952: 2 for the Route 5 Cut
    // hunt), bought before the Potions so the money goes there first.
    let poke_target = s
        .plan
        .params
        .marts
        .iter()
        .filter(|m| m.after == "brock" && m.topup)
        .map(|m| m.poke as u16)
        .max()
        .unwrap_or(0);
    let have_balls = super::dex::ball_count(s);
    let mut want = vec![("ITEM_REPEL", repels_wanted(s))];
    let ball_target = (balls + have_balls).max(poke_target);
    if ball_target > have_balls {
        want.push(("ITEM_POKE_BALL", ball_target));
    }
    // `marts` `potions` after `brock` (`mid_bag`: 10 in plans 1910 / 1930 / 1952) is a top-up target too.
    let mart_potions = s
        .plan
        .params
        .marts
        .iter()
        .filter(|m| m.after == "brock" && m.topup)
        .map(|m| m.potions as u16)
        .max()
        .unwrap_or(0);
    // Playbook `pewter_potions`: the Potion top-up target (else the plan's stock, 10).
    let potions =
        pb_param(s, "pewter_potions").map_or(stock.max(mart_potions), |v| v.max(0.0) as u16);
    want.push(("ITEM_POTION", potions));
    if !super::early2::pb_cerulean_mart(s) {
        // The Cerulean mart's list moved here (playbook `cerulean_mart` 0; Main97 buys Awakenings at
        // Pewter, video-analysis/main97-torrent.md): both are Pewter mart rows
        // (`decompiled/data/maps/PewterCity_Mart/scripts.inc:27,29`). Top-up targets, after the Potions.
        // Playbook `pewter_awakenings` overrides the plan's `awakenings` (3).
        let awak = pb_param(s, "pewter_awakenings")
            .map_or(s.plan.params.awakenings as u16, |v| v.max(0.0) as u16);
        if awak > 0 {
            want.push(("ITEM_AWAKENING", awak));
        }
        want.push(("ITEM_ANTIDOTE", 2));
    }
    super::shop::mart_topup(
        s,
        mart,
        None,
        &want,
        "Repels for Mt. Moon, Potions for the fights to Cerulean",
    )?;
    go_map(s, PEWTER, &Opts::default())?;
    Ok(())
}

/// `route3`, `route3-trainers`: the plan's forced Route 3 trainers (`fight_lists`
/// `route3-trainers`: Colton (object 8), Greg (5), James (3) of `Route3/map.json`) in walking
/// order, the others passed (Ben, Robin, ...: review items 16, 17, sight lines are the walker's),
/// then Route 4 into its Pokémon Center, where the run checkpoints as `mt-moon-pc`.
fn route3(s: &mut Session) -> PResult<()> {
    s.carry_faint_dead = true;
    let list: Vec<String> = s
        .plan
        .params
        .fight_lists
        .get("route3-trainers")
        .cloned()
        .unwrap_or_default();
    let objs = [
        ("TRAINER_BUG_CATCHER_COLTON", 8u8),
        ("TRAINER_BUG_CATCHER_GREG", 5),
        ("TRAINER_BUG_CATCHER_JAMES", 3),
    ];
    for (tr, local) in objs {
        if !list.iter().any(|t| t == tr) {
            continue;
        }
        s.seg = "route3".into();
        preheal(s, "route3-trainers", tr)?;
        s.seg = "route3-trainers".into();
        super::legs::talk_to(s, "MAP_ROUTE3", local)?;
        settle(s)?;
        starter_alive(s, tr)?;
        // A playbook hunt right after this trainer (the Route 3 Spearow after James), from where the fight
        // left the player: the hunt paces the grass pair nearest to it (`dex::pace_pairs`).
        s.seg = "route3".into();
        super::pbook::run_hunts(s, tr)?;
        starter_alive(s, "Route 3 hunt")?;
    }
    s.seg = "route3".into();
    go_map(s, "MAP_ROUTE4_POKEMON_CENTER_1F", &Opts::default())?;
    starter_alive(s, "Route 3")?;
    route4_center(s)?;
    super::legs::split(s, "Mt. Moon PC", "route3-trainers")
}

/// The Route 4 Center (review items 18, 19): heal per `mt_moon_heal` (R3 key; the model charges
/// no heal here, so default off), the Magikarp salesman per `route4_magikarp` (R3 key, item 19
/// CONFIRMED: default on; 500, `Route4_PokemonCenter_1F/scripts.inc:1,23-53`, object 2; YES to
/// buy, NO to the nickname).
fn magikarp_planned(s: &Session) -> bool {
    s.plan.params.route4_magikarp
        || s.plan.params.specials.iter().any(|sp| {
            sp.after == "route4"
                && sp.kind == "buy"
                && sp.species.iter().any(|x| x == "SPECIES_MAGIKARP")
        })
}

pub(crate) fn route4_center(s: &mut Session) -> PResult<()> {
    let center = "MAP_ROUTE4_POKEMON_CENTER_1F";
    if magikarp_planned(s) && !flag(s, "FLAG_BOUGHT_MAGIKARP") {
        let money = super::ram::Ram::new(&s.obs).money(s.hf.rec.emu());
        if money >= 500 {
            // Driven by what is on screen, not by a fixed sequence of boxes (2026-11-28,
            // `pbook-p4-s5`: a fixed "yes/no, YES, yes/no, NO" soft-locked when the purchase had
            // already happened). `dex::run_npc` answers each yes/no box by whether the Magikarp is
            // owned: YES to the sale (`scripts.inc:33-44`), NO to the nickname once `givemon` has
            // set the caught flag (`scripts.inc:49,57`; `ScriptGiveMon`,
            // `decompiled/src/script_pokemon_util.c:59-67`), the default name on a naming screen;
            // it returns when the player is free, so the "no refunds" text of a salesman already
            // paid (`scripts.inc:26,121-124`) ends it too.
            super::legs::talk_to(s, center, 2)?;
            let karp = s
                .plan
                .dex
                .species
                .iter()
                .find(|sp| sp.name == "SPECIES_MAGIKARP")
                .map_or(0, |sp| sp.dex);
            super::dex::run_npc(s, karp, None)?;
            let got = flag(s, "FLAG_BOUGHT_MAGIKARP");
            s.event(
                "decision",
                format!("Magikarp bought at the Route 4 Center: {got} (${money} before)"),
                json!({"bought": got, "money": money, "plan_key": "route4_magikarp"}),
            );
        } else {
            s.event(
                "warn",
                format!("Magikarp not bought: ${money} < 500"),
                json!({"money": money}),
            );
        }
    }
    let heal = match s.pb.as_ref() {
        Some(r) => {
            let (e, sec) = (r.engine(), r.section());
            let o = super::pbook::field_obs(s);
            sec.is_some_and(|sec| e.branch(sec, "mt-moon-center", &o))
        }
        None => s.plan.params.mt_moon_heal,
    };
    if heal {
        super::legs::center_heal(s, center)?;
    }
    Ok(())
}

fn noop(_s: &mut Session) -> PResult<()> {
    Ok(())
}

pub fn stages() -> Vec<Stage> {
    vec![
        Stage {
            name: "power-on",
            run: noop,
        },
        Stage {
            name: "starter",
            run: starter,
        },
        Stage {
            name: "rival-lab",
            run: rival_lab,
        },
        Stage {
            name: "viridian",
            run: to_viridian,
        },
        Stage {
            name: "parcel",
            run: parcel,
        },
        Stage {
            name: "deliver",
            run: deliver,
        },
        Stage {
            name: "tutorial",
            run: tutorial,
        },
        Stage {
            name: "forest-north",
            run: forest,
        },
        Stage {
            name: "pewter-gym",
            run: to_pewter,
        },
        Stage {
            name: "brock",
            run: brock,
        },
        Stage {
            name: "pewter-mart",
            run: pewter_mart,
        },
        Stage {
            name: "mt-moon-pc",
            run: route3,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_table_matches_the_doc() {
        // doc 3.4: P(hits <= 6 in 60 forest rolls) = 21.8 % over all 65536 seeds.
        let n = (0..65536u32)
            .filter(|&sd| wild_hits(sd, 60, 14) <= 6)
            .count() as f64;
        assert!((n / 65536.0 - 0.218).abs() < 0.01, "{}", n / 65536.0);
    }
}
