//! Objective (a): the playbook to Misty, then the old model after Misty (`human-run/NEXT.md`, the first
//! deliverable). Half honest by construction: the old model's post-Misty part keeps its own
//! (full-knowledge) policy.
//!
//! Method: the old model (`sim::attempt`, plan 2013) is run with no resets; each attempt that passes
//! `misty-badge` gives a post-Misty trajectory (run clock at every later split, its end, finished or
//! dead). A playbook attempt that beats Misty at timer `t` takes a random trajectory, shifted by
//! `t - (its own misty-badge clock)`, and the old plan's reset table at the rung decides at every later
//! split. Expected hours = all wall time / attempts that finish under the rung's target.
use crate::eval::{rung_frames, rung_name, Plan, LADDER_MINUTES};
use crate::rng::Rng;
use crate::sim::{self, Probe};

use super::simx::{AttemptRes, End};

const FPS: f64 = 59.7275;

pub struct OldTraj {
    /// Run clock at `misty-badge` (seconds).
    pub misty: f64,
    /// Later splits: (segment index, run clock in seconds).
    pub splits: Vec<(usize, f64)>,
    pub end: f64,
    pub finished: bool,
}

/// Old-model attempts with no resets that pass `misty-badge`, and how many were tried.
pub fn old_trajs(plan: &Plan, seed: u64, n: u64) -> (Vec<OldTraj>, u64) {
    use rayon::prelude::*;
    let mi = plan
        .segs
        .iter()
        .position(|s| s.name == "misty-badge")
        .expect("misty-badge segment");
    let v: Vec<Option<OldTraj>> = (0..n)
        .into_par_iter()
        .map_init(
            || plan.ctx(),
            |ctx, k| {
                let mut p = Probe::default();
                let o = sim::attempt(ctx, seed, k, None, None, None, Some(&mut p));
                let at = p.split_log.iter().find(|s| s.0 as usize == mi)?;
                let misty = at.1 as f64 / FPS;
                Some(OldTraj {
                    misty,
                    splits: p
                        .split_log
                        .iter()
                        .filter(|s| s.0 as usize > mi)
                        .map(|s| (s.0 as usize, s.1 as f64 / FPS))
                        .collect(),
                    end: o.run as f64 / FPS,
                    finished: o.finished,
                })
            },
        )
        .collect();
    (v.into_iter().flatten().collect(), n)
}

/// The old plan's reset thresholds (seconds per segment index) at a rung, and the rung's target.
pub fn thresholds(plan: &Plan, rung: &str) -> (Vec<f64>, f64) {
    let ctx = plan.ctx();
    let r = (0..LADDER_MINUTES.len())
        .find(|&r| rung_name(r) == rung)
        .unwrap_or_else(|| panic!("unknown rung {rung}"));
    let target = rung_frames(r) as f64 / FPS;
    let tab = ctx
        .cut_tables
        .iter()
        .find(|(f, _)| *f == rung_frames(r))
        .map(|(_, v)| v.iter().map(|x| x / FPS).collect())
        .unwrap_or_else(|| vec![f64::NAN; plan.segs.len()]);
    (tab, target)
}

pub struct Eht {
    pub hours: f64,
    pub successes: u64,
    pub attempts: u64,
    pub post_resets: u64,
    pub post_deaths: u64,
}

/// [`eht`] without sampling: each Misty-beating playbook attempt is averaged over every trajectory
/// (expected successes and expected post-Misty wall time), so the estimate is smooth in the playbook's
/// parameters (the optimiser's objective).
pub fn eht_exact(pb: &[AttemptRes], trajs: &[OldTraj], thr: &[f64], target: f64) -> Eht {
    let (mut wall, mut succ, mut resets, mut deaths) = (0.0, 0.0, 0.0, 0.0);
    let k = trajs.len().max(1) as f64;
    for a in pb {
        wall += a.wall_s;
        if a.end != End::Done {
            continue;
        }
        for tr in trajs {
            let d = a.timer_s - tr.misty;
            let cut = tr
                .splits
                .iter()
                .find(|&&(i, c)| thr.get(i).is_some_and(|t| t.is_finite() && c + d > *t))
                .map(|&(_, c)| c);
            match cut {
                Some(c) => {
                    resets += 1.0 / k;
                    wall += (c - tr.misty) / k;
                }
                None => {
                    wall += (tr.end - tr.misty) / k;
                    if tr.finished && tr.end + d <= target {
                        succ += 1.0 / k;
                    } else if !tr.finished {
                        deaths += 1.0 / k;
                    }
                }
            }
        }
    }
    Eht {
        hours: if succ > 0.0 {
            wall / succ / 3600.0
        } else {
            f64::INFINITY
        },
        successes: succ.round() as u64,
        attempts: pb.len() as u64,
        post_resets: resets.round() as u64,
        post_deaths: deaths.round() as u64,
    }
}

/// Combine playbook attempts with old trajectories (each Misty-beating playbook attempt is paired with
/// `reps` random trajectories to cut the variance).
pub fn eht(
    pb: &[AttemptRes],
    trajs: &[OldTraj],
    thr: &[f64],
    target: f64,
    reps: u32,
    seed: u64,
) -> Eht {
    let mut rng = Rng::new(seed, 0, 0xEE);
    let (mut wall, mut succ, mut n, mut resets, mut deaths) = (0.0, 0u64, 0u64, 0u64, 0u64);
    for a in pb {
        for _ in 0..reps {
            n += 1;
            wall += a.wall_s;
            if a.end != End::Done || trajs.is_empty() {
                continue;
            }
            let tr = &trajs[rng.below(trajs.len() as u32) as usize];
            let d = a.timer_s - tr.misty;
            let mut cut = None;
            for &(i, c) in &tr.splits {
                if thr.get(i).is_some_and(|t| t.is_finite() && c + d > *t) {
                    cut = Some(c);
                    break;
                }
            }
            match cut {
                Some(c) => {
                    resets += 1;
                    wall += c - tr.misty;
                }
                None => {
                    wall += tr.end - tr.misty;
                    if tr.finished && tr.end + d <= target {
                        succ += 1;
                    } else if !tr.finished {
                        deaths += 1;
                    }
                }
            }
        }
    }
    Eht {
        hours: if succ > 0 {
            wall / succ as f64 / 3600.0
        } else {
            f64::INFINITY
        },
        successes: succ,
        attempts: n,
        post_resets: resets,
        post_deaths: deaths,
    }
}
