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
    /// Expected successes, unrounded.
    pub successes_f: f64,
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
        successes_f: succ,
        attempts: pb.len() as u64,
        post_resets: resets.round() as u64,
        post_deaths: deaths.round() as u64,
    }
}

/// What one second at Misty and one percentage point of death are worth, under (a) and (b).
pub struct Exchange {
    /// (b): wall seconds per Misty beaten, and (a): expected hours.
    pub b: f64,
    pub a_h: f64,
    /// d(b)/dt in seconds per second at Misty, and d ln (a) / dt in per cent per second (central
    /// difference over `dt`).
    pub b_per_s: f64,
    pub a_pct_per_s: f64,
    /// The change of (b) in seconds and of (a) in per cent when 1 % of the attempts that beat Misty
    /// instead die in Misty's battle (wall time unchanged up to Misty, no post-Misty time).
    pub b_per_pp: f64,
    pub a_pct_per_pp: f64,
}

impl Exchange {
    /// Seconds at Misty that cost as much as one percentage point of death, under (b) and (a).
    pub fn s_per_pp(&self) -> (f64, f64) {
        (
            self.b_per_pp / self.b_per_s,
            self.a_pct_per_pp / self.a_pct_per_s,
        )
    }
}

/// Every Misty-beating attempt `d` seconds later at Misty (and `d` more wall seconds).
fn shifted(pb: &[AttemptRes], d: f64) -> Vec<AttemptRes> {
    pb.iter()
        .map(|a| {
            let mut a = a.clone();
            if a.end == End::Done {
                a.timer_s += d;
                a.wall_s += d;
            }
            a
        })
        .collect()
}

/// The exchange rate between time at Misty and deaths, at the playbook's own operating point.
pub fn exchange(
    pb: &[AttemptRes],
    trajs: &[OldTraj],
    thr: &[f64],
    target: f64,
    dt: f64,
) -> Exchange {
    let b_of = |v: &[AttemptRes]| {
        let w: f64 = v.iter().map(|a| a.wall_s).sum();
        w / v.iter().filter(|a| a.end == End::Done).count().max(1) as f64
    };
    let a_of = |v: &[AttemptRes]| eht_exact(v, trajs, thr, target).hours;
    let (b, a_h) = (b_of(pb), a_of(pb));
    let (lo, hi) = (shifted(pb, -dt), shifted(pb, dt));
    let b_per_s = (b_of(&hi) - b_of(&lo)) / (2.0 * dt);
    let a_pct_per_s = 100.0 * (a_of(&hi) / a_of(&lo)).ln() / (2.0 * dt);
    // 1 % of all attempts move from "beat Misty" to "died at Misty": the Misty beaters shrink by the
    // fraction r, their post-Misty wall and successes with them, the wall up to Misty stays.
    let n = pb.len() as f64;
    let done = pb.iter().filter(|a| a.end == End::Done).count() as f64;
    let r = 0.01 * n / done.max(1.0);
    let pre: f64 = pb.iter().map(|a| a.wall_s).sum();
    let e = eht_exact(pb, trajs, thr, target);
    let succ = e.successes_f;
    let post = e.hours * 3600.0 * succ - pre;
    let a_dead = (pre + post * (1.0 - r)) / (succ * (1.0 - r)) / 3600.0;
    let b_dead = pre / (done * (1.0 - r));
    Exchange {
        b,
        a_h,
        b_per_s,
        a_pct_per_s,
        b_per_pp: b_dead - b,
        a_pct_per_pp: 100.0 * (a_dead / a_h).ln(),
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
        successes_f: succ as f64,
        attempts: n,
        post_resets: resets,
        post_deaths: deaths,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn att(end: End, t: f64) -> AttemptRes {
        AttemptRes {
            end,
            timer_s: t,
            wall_s: t,
            off_s: 0.0,
            splits: vec![],
            level: 0,
            owned: vec![],
            wild: 0,
            turns: 0,
            lost: vec![],
            hunt_s: 0.0,
            hunt_checks: 0,
            fights: vec![],
        }
    }

    /// (b) prices a second at Misty at one second and a point of death at about (b) / P(Misty) / 100;
    /// (a) with a hard target prices the second through the trajectories that cross it.
    #[test]
    fn exchange_rates_by_hand() {
        let mut pb: Vec<_> = (0..90).map(|_| att(End::Done, 1800.0)).collect();
        pb.extend((0..10).map(|_| att(End::Death("x".into()), 900.0)));
        // Two old trajectories at Misty 1800: one ends at 5000 (5 s under the target 5005), one at
        // 5100 (never under it).
        let tr = |end| OldTraj {
            misty: 1800.0,
            splits: vec![],
            end,
            finished: true,
        };
        let trajs = vec![tr(5000.0), tr(5100.0)];
        let x = exchange(&pb, &trajs, &[], 5005.0, 1.0);
        let b = (90.0 * 1800.0 + 10.0 * 900.0) / 90.0;
        assert!((x.b - b).abs() < 1e-9);
        assert!((x.b_per_s - 1.0).abs() < 1e-9);
        // 1 % of 100 attempts is one Misty beater of 90 lost.
        assert!((x.b_per_pp - (b * 90.0 / 89.0 - b)).abs() < 1e-9);
        // Within +-1 s no success moves: (a) pays only the wall time.
        assert!(x.a_pct_per_s > 0.0 && x.a_pct_per_s < 0.05);
        assert!(x.a_pct_per_pp > 0.0);
        // At +-10 s the first trajectory falls over the target: (a) jumps.
        let y = exchange(&pb, &trajs, &[], 5005.0, 10.0);
        assert!(y.a_pct_per_s > 1.0);
    }
}
