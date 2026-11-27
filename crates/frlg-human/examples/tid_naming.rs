//! The trainer ID as a timer readout (`human-run/video-analysis/main97-tid-starter.md`).
//!
//! The visible ID No. is the TM1 value read at the player naming screen's exit:
//! `DoNamingScreen` starts TM1 for the player template (`decompiled/src/naming_screen.c:427-428`,
//! `src/main.c:259-262`), `MainState_Exit` calls `SeedRngAndSetTrainerId` after the fade-out
//! (`naming_screen.c:716-723`, `main.c:264-270`), and `CB2_NewGame` -> `InitPlayerTrainerId` makes
//! the low half of the trainer ID `gTrainerId` (`oak_speech.c:1784`, `overworld.c:1527-1532`,
//! `new_game.c:54-58,123`).
//!
//!     tid_naming run <rom> <sym> <save|-> <G> <P> <E> <X> [<rE> <rX> [<timeline.tsv>]]
//!         Boot with the save, title A at title-ready + 640 (Main97's press, `main97-target-frame.md`),
//!         then place four events at frames relative to that title A:
//!           G  the main-menu A on NEW GAME (DOWN first, the cursor starts on CONTINUE);
//!           P  `PlayBGM(MUS_ROUTE24)` (`oak_speech.c:1116`; first frame `Task_OakSpeech_WelcomeToTheWorld`);
//!           E  the naming-screen entry (the frame whose end shows `REG_TM1CNT_H` = 0x80);
//!           X  the naming-screen exit (the frame whose end shows `REG_TM1CNT_H` back to 0).
//!         Between the events the policy mashes A every other frame (Oak speech) or types one
//!         letter, START, A (naming screen). Each event is placed by delaying the last press the
//!         event needs. Prints one row per (E + dE, X + dX), |dE| <= rE, |dX| <= rX:
//!         `G P E X tm1` with the frames actually reached. A target earlier than the policy can
//!         reach prints the earliest reachable frame instead and `early` in the last column.
//!         With <timeline.tsv>, writes the mean screen colour per frame (title A = frame 0) for the
//!         centre run, to anchor the video's fades to these events.
use std::io::Write;
use std::path::Path;

use frlg_emu::{keys, Emu, SaveState, SymbolTable};
use frlg_route::Observer;

const TM1CNT_H: u32 = 0x0400_0106;

struct Run<'a> {
    e: Emu,
    f: i64,
    obs: &'a Observer,
    syms: &'a SymbolTable,
    tl: Option<Vec<(i64, [u64; 3])>>,
}

impl Run<'_> {
    fn step(&mut self, k: u16) {
        self.e.step(k);
        self.f += 1;
        if let Some(tl) = self.tl.as_mut() {
            let px = self.e.screen_rgba();
            let n = (px.len() / 4) as u64;
            let mut s = [0u64; 3];
            for c in px.chunks_exact(4) {
                for i in 0..3 {
                    s[i] += c[i] as u64;
                }
            }
            tl.push((self.f, [s[0] / n, s[1] / n, s[2] / n]));
        }
    }
    fn snap(&mut self) -> (SaveState, i64) {
        (self.e.save_state().unwrap(), self.f)
    }
    fn restore(&mut self, s: &(SaveState, i64)) {
        self.e.load_state(&s.0).unwrap();
        self.f = s.1;
        if let Some(tl) = self.tl.as_mut() {
            tl.retain(|r| r.0 <= s.1);
        }
    }
    fn task(&mut self, name: &str) -> bool {
        self.obs.task_active(&mut self.e, name)
    }

    /// Run `policy` (keys by step index) until `pred`; then move the last press the event needs so
    /// that `pred` first holds at the end of frame `target`. Returns (frame reached, early flag).
    fn place(
        &mut self,
        target: i64,
        policy: &dyn Fn(&mut Run, usize) -> u16,
        pred: &dyn Fn(&mut Run) -> bool,
    ) -> (i64, bool) {
        let mut hist: Vec<((SaveState, i64), u16)> = Vec::new();
        let mut i = 0usize;
        while !pred(self) {
            let k = policy(self, i);
            hist.push((self.snap(), k));
            self.step(k);
            i += 1;
            assert!(i < 30000, "event never reached");
        }
        let natural = self.f;
        let end = self.snap();
        if natural >= target {
            return (natural, natural > target);
        }
        // The last needed press: the latest press whose removal (idle from just before it)
        // no longer reaches `pred` within a margin.
        let mut need = None;
        for j in (0..hist.len()).rev() {
            if hist[j].1 == 0 {
                continue;
            }
            self.restore(&hist[j].0);
            let lim = natural + 600;
            let mut ok = false;
            while self.f < lim {
                self.step(0);
                if pred(self) {
                    ok = true;
                    break;
                }
            }
            if !ok {
                need = Some(j);
                break;
            }
        }
        let j = need.expect("no needed press");
        let (st, key) = (hist[j].0.clone(), hist[j].1);
        let mut d = target - natural;
        for _ in 0..6 {
            self.restore(&st);
            for _ in 0..d {
                self.step(0);
            }
            self.step(key);
            let lim = target + 600;
            while !pred(self) && self.f < lim {
                self.step(0);
            }
            if self.f == target {
                return (target, false);
            }
            d += target - self.f;
            if d < 0 {
                break;
            }
        }
        // Could not hit it exactly (a press the game reads only every other frame, say).
        self.restore(&end);
        (natural, true)
    }
}

fn title_ready(e: &mut Emu, syms: &SymbolTable, tasks: u32) -> bool {
    (0..16u32).any(|i| {
        let base = tasks + i * 40;
        e.read8(base + 4) != 0
            && matches!(syms.covering(e.read32(base)), Some((n, _)) if n == "Task_TitleScreenMain")
            && e.read16(base + 8) == 3
            && e.read16(base + 10) == 1
    })
}

fn run(a: &[String]) {
    let rom = Path::new(&a[0]);
    let syms = SymbolTable::load(Path::new(&a[1])).expect("sym");
    let save = (a[2] != "-").then(|| std::fs::read(&a[2]).expect("save"));
    let p: Vec<i64> = a[3..7].iter().map(|v| v.parse().unwrap()).collect();
    let (g_t, p_t, e_t, x_t) = (p[0], p[1], p[2], p[3]);
    let r_e: i64 = a.get(7).map_or(0, |v| v.parse().unwrap());
    let r_x: i64 = a.get(8).map_or(0, |v| v.parse().unwrap());
    let tl_path = a.get(9).cloned();
    let obs = Observer::new(syms.clone()).expect("obs");
    let tasks = syms.get("gTasks").unwrap().addr;
    let tid = syms.get("gTrainerId").unwrap().addr;

    let mut e = Emu::new(rom).expect("rom");
    frlg_emu::boot_with_default_bios(&mut e).expect("bios");
    e.reset();
    if let Some(s) = &save {
        e.load_save_bytes(s).expect("save");
        e.reset();
    }
    while !title_ready(&mut e, &syms, tasks) {
        e.step(0);
    }
    // Ready frame r: the press is on frame r + 640 (counting as `encounter_seed cfg` does).
    e.idle(640);
    let mut r = Run {
        e,
        f: -1,
        obs: &obs,
        syms: &syms,
        tl: None,
    };
    r.step(keys::A); // title A = frame 0
    if tl_path.is_some() {
        r.tl = Some(Vec::new());
    }
    // Main menu: wait for input, DOWN to NEW GAME, then A on G.
    let menu_ready = |r: &mut Run| {
        let fading = r.e.read8(r.syms.get("gPaletteFade").unwrap().addr + 7) & 0x80 != 0;
        !fading && r.task("Task_HandleMenuInput")
    };
    while !menu_ready(&mut r) {
        r.step(0);
    }
    r.step(keys::DOWN);
    r.step(0);
    while r.f < g_t - 1 {
        r.step(0);
    }
    r.step(keys::A);
    let g = r.f;
    // Policy variants for the sensitivity checks: TIDN_MASH = mash period (default 2),
    // TIDN_TYPE = frames between the keyboard opening and the letter (START 2 frames later).
    let env = |k: &str, d: usize| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let per = env("TIDN_MASH", 2);
    let (t_a, t_s) = (env("TIDN_TYPE", 0), env("TIDN_TYPE", 0) + 2);
    let mash = move |_r: &mut Run, i: usize| if i.is_multiple_of(per) { keys::A } else { 0 };
    let (pp, p_early) = r.place(p_t, &mash, &|r| r.task("Task_OakSpeech_WelcomeToTheWorld"));
    let at_p = r.snap();
    let mut o = std::io::stdout().lock();
    for de in -r_e..=r_e {
        r.restore(&at_p);
        let (ee, e_early) = r.place(e_t + de, &mash, &|r| r.e.read16(TM1CNT_H) == 0x80);
        let at_e = r.snap();
        for dx in -r_x..=r_x {
            r.restore(&at_e);
            // Wait for the keyboard, then A (one letter), START (cursor to OK), A, A, ...
            let i0 = std::cell::Cell::new(usize::MAX);
            let name = |r: &mut Run, i: usize| -> u16 {
                if i0.get() == usize::MAX {
                    if !r.obs.naming_screen_accepting_input(&mut r.e) {
                        return 0;
                    }
                    i0.set(i);
                }
                match i - i0.get() {
                    n if n == t_a => keys::A,
                    n if n == t_s => keys::START,
                    n if n >= t_s + 2 && n % 2 == 0 => keys::A,
                    _ => 0,
                }
            };
            let (xx, x_early) = r.place(x_t + dx, &name, &|r| r.e.read16(TM1CNT_H) == 0);
            let v = r.e.read16(tid);
            let flag = if p_early || e_early || x_early {
                "early"
            } else {
                "ok"
            };
            writeln!(o, "{g}\t{pp}\t{ee}\t{xx}\t{v}\t{flag}").unwrap();
            if let (Some(path), true) = (&tl_path, de == 0 && dx == 0) {
                // Run on to the rival screen so the fade after the naming screen is covered.
                for _ in 0..240 {
                    r.step(0);
                }
                let mut w = std::fs::File::create(path).unwrap();
                writeln!(w, "frame\tr\tg\tb").unwrap();
                for (f, c) in r.tl.as_ref().unwrap() {
                    writeln!(w, "{f}\t{}\t{}\t{}", c[0], c[1], c[2]).unwrap();
                }
            }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("run") => run(&a[1..]),
        _ => {
            eprintln!("usage: tid_naming run ... (see the module doc)");
            std::process::exit(2);
        }
    }
}
