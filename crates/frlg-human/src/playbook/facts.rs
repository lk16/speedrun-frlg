//! Damage and speed facts for the rendered playbook, computed by the battle engine (`battle.rs`:
//! the decomp's damage pipeline, `decompiled/src/pokemon.c:2385-2666`).
//!
//! The population is every *accepted* starter: the setup's natures times every IV from the minimum to
//! 31, at the trainer plan's expected level, with no EVs. A condition that every accepted starter meets
//! is left out. A stat threshold is stated on the displayed stat, which already includes EVs, so it
//! stays true later in the run (EVs only add).
use crate::battle::{self, Mon};
use crate::data::{Dex, PartyMon};

use super::schema::StarterTarget;

/// Stat columns of [`Mon::stat`] and their summary-screen names.
const STAT_NAMES: [&str; 5] = ["Atk", "Def", "Spe", "SpA", "SpD"];

/// The starter line's species at `level` (level evolutions only, `EVO_LEVEL`).
pub fn species_at(dex: &Dex, starter: usize, level: u32) -> usize {
    let mut sp = starter;
    loop {
        let next = dex.species[sp]
            .evo
            .iter()
            .find(|(m, p, _)| m == "EVO_LEVEL" && p.parse::<u32>().is_ok_and(|l| level >= l))
            .map(|e| e.2);
        match next {
            Some(n) => sp = n,
            None => return sp,
        }
    }
}

fn nature_index(name: &str) -> Option<u8> {
    frlg_mon::stats::NATURE_NAMES
        .iter()
        .position(|n| n.eq_ignore_ascii_case(name))
        .map(|i| i as u8)
}

/// Every accepted starter at `level` that differs in stat column `col` (`Mon::stat` index): one mon per
/// (nature, IV of that stat), the other IVs at their minimum.
fn population(
    dex: &Dex,
    target: &StarterTarget,
    starter: usize,
    level: u32,
    badges: u8,
    col: usize,
) -> Vec<Mon> {
    // `Mon::stat` columns Atk, Def, Spe, SpA, SpD are IV indices 1, 2, 3, 4, 5.
    let iv_i = col + 1;
    let sp = species_at(dex, starter, level);
    let mut out = vec![];
    for n in &target.natures {
        let Some(nat) = nature_index(n) else { continue };
        for iv in target.min_iv[iv_i]..=31 {
            let mut ivs = target.min_iv;
            ivs[iv_i] = iv;
            out.push(battle::make_mon(dex, sp, level, ivs, [0; 6], nat, badges));
        }
    }
    out
}

/// Hits of `mv` that always knock out `foe` (min roll, no crit), `None` if the move does no damage.
fn hits(dex: &Dex, me: &Mon, foe: &Mon, mv: usize) -> Option<i32> {
    let (lo, _) = battle::damage_range(dex, me, foe, mv);
    (lo > 0).then(|| (foe.max_hp + lo - 1) / lo)
}

/// The KO fact of `mv` used by the starter at `level` on `foe`: "OHKO", "OHKO if SpA >= 27",
/// "2 hits", "2 hits; OHKO if SpA >= 30", with "in Torrent" when `torrent`, and the accuracy when it is
/// below 100. Empty for a status move.
#[allow(clippy::too_many_arguments)]
pub fn ko_fact(
    dex: &Dex,
    target: &StarterTarget,
    starter: usize,
    level: u32,
    badges: u8,
    mv: usize,
    foe: &PartyMon,
    torrent: bool,
) -> String {
    let m = &dex.moves[mv];
    if m.power == 0 {
        return String::new();
    }
    let col = if battle::is_physical(m.mtype) { 0 } else { 3 };
    let e = battle::enemy_mon(dex, foe);
    let mut rows: Vec<(i32, i32)> = population(dex, target, starter, level, badges, col)
        .into_iter()
        .filter_map(|mut me| {
            me.force_torrent = torrent;
            hits(dex, &me, &e, mv).map(|h| (me.stat[col], h))
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    rows.sort();
    let worst = rows.iter().map(|r| r.1).max().unwrap();
    let best = rows.iter().map(|r| r.1).min().unwrap();
    let name = |h: i32| {
        if h == 1 {
            "OHKO".to_string()
        } else {
            format!("{h} hits")
        }
    };
    let mut s = if worst == best {
        name(worst)
    } else {
        // The smallest stat at which the best count is guaranteed (monotone in the stat).
        let thr = rows.iter().find(|r| r.1 == best).unwrap().0;
        format!(
            "{}; {} if {} >= {thr}",
            name(worst),
            name(best),
            STAT_NAMES[col]
        )
    };
    if torrent {
        s.push_str(" in Torrent");
    }
    if m.acc > 0 && m.acc < 100 {
        s.push_str(&format!(", {} % acc", m.acc));
    }
    s
}

/// The KO fact of a Water move out of Torrent, with the Torrent count after it when Torrent changes it
/// (x1.5 Water power at HP <= max / 3, `decompiled/src/pokemon.c:2500-2501`): "2 hits; OHKO in Torrent".
/// Other moves get the plain fact.
#[allow(clippy::too_many_arguments)]
pub fn ko_fact_both(
    dex: &Dex,
    target: &StarterTarget,
    starter: usize,
    level: u32,
    badges: u8,
    mv: usize,
    foe: &PartyMon,
) -> String {
    let out = ko_fact(dex, target, starter, level, badges, mv, foe, false);
    // Type 11 is Water (`decompiled/include/constants/pokemon.h` TYPE_WATER).
    if out.is_empty() || dex.moves[mv].mtype != 11 {
        return out;
    }
    let tor = ko_fact(dex, target, starter, level, badges, mv, foe, true);
    // ko_fact writes "<count>[; <count> if <stat> >= n] in Torrent"; restate it as
    // "<count> in Torrent[ if <stat> >= n]" and keep only what differs from the plain fact.
    let tor = tor.trim_end_matches(" in Torrent");
    if tor == out {
        return out;
    }
    let in_torrent = |part: &str| match part.split_once(" if ") {
        Some((n, cond)) => format!("{n} in Torrent if {cond}"),
        None => format!("{part} in Torrent"),
    };
    let plain_worst = out.split("; ").next().unwrap_or("");
    let parts: Vec<&str> = tor.split("; ").collect();
    let extra: Vec<String> = if parts.len() == 2 && parts[0] == plain_worst {
        // The same worst case: only the better Torrent count is new.
        vec![in_torrent(parts[1])]
    } else {
        parts.iter().map(|p| in_torrent(p)).collect()
    };
    format!("{out}; {}", extra.join("; "))
}

/// The most one move of `foe` can take off any accepted starter at `level` (the max roll, the lowest
/// Def / SpD the setup accepts): `(move name, without a crit, with a crit)`, the move with the largest
/// non-crit hit. `None` when the foe has no damaging move. A carry with more HP than the first number
/// survives any non-crit hit; more than the second, any hit at all.
pub fn worst_hit(
    dex: &Dex,
    target: &StarterTarget,
    starter: usize,
    level: u32,
    badges: u8,
    foe: &PartyMon,
) -> Option<(String, i32, i32)> {
    let e = battle::enemy_mon(dex, foe);
    let sp = species_at(dex, starter, level);
    let mut best: Option<(String, i32, i32)> = None;
    for n in &target.natures {
        let Some(nat) = nature_index(n) else { continue };
        let me = battle::make_mon(dex, sp, level, target.min_iv, [0; 6], nat, badges);
        for &mv in &e.moves {
            let hi = battle::damage_max(dex, &e, &me, mv, false);
            let crit = battle::damage_max(dex, &e, &me, mv, true);
            if hi > 0
                && best
                    .as_ref()
                    .is_none_or(|b| hi > b.1 || (hi == b.1 && crit > b.2))
            {
                best = Some((dex.moves[mv].name.clone(), hi, crit));
            }
        }
    }
    best
}

/// Who moves first at equal priority: "outspeeds", "outspeeds if Spe >= 21", "slower", or empty
/// when some accepted starters tie and none is faster (ties are a coin flip, `battle_main.c:3400-3499`).
pub fn speed_fact(
    dex: &Dex,
    target: &StarterTarget,
    starter: usize,
    level: u32,
    badges: u8,
    foe: &PartyMon,
) -> String {
    let e = battle::enemy_mon(dex, foe);
    let pop = population(dex, target, starter, level, badges, 2);
    // Thunder Badge (bit 2) speed boost ×1.1 for the player (`GetWhoStrikesFirst`).
    let spe = |m: &Mon| m.stat[2] * m.badge[2] / 100;
    let foe_spe = e.stat[2];
    let faster: Vec<i32> = pop
        .iter()
        .filter(|m| spe(m) > foe_spe)
        .map(|m| m.stat[2])
        .collect();
    if faster.len() == pop.len() {
        "outspeeds".into()
    } else if faster.is_empty() {
        if pop.iter().all(|m| spe(m) < foe_spe) {
            "slower".into()
        } else {
            String::new()
        }
    } else {
        format!("outspeeds if Spe >= {}", faster.iter().min().unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facts_follow_the_damage_engine() {
        let dex = Dex::load();
        let t = StarterTarget {
            natures: vec!["Rash".into(), "Mild".into()],
            min_iv: [15, 0, 0, 25, 29, 15],
            source: "test".into(),
            frame_lo: 0,
            frame_hi: 0,
        };
        let sq = dex.id("SPECIES_SQUIRTLE");
        assert_eq!(species_at(&dex, sq, 15), sq);
        assert_eq!(species_at(&dex, sq, 16), dex.id("SPECIES_WARTORTLE"));
        let brock = dex.fight("TRAINER_LEADER_BROCK");
        let geodude = &brock.full[0];
        let wg = dex.move_id("MOVE_WATER_GUN");
        let f = ko_fact(&dex, &t, sq, 13, 0, wg, geodude, false);
        assert!(f.contains("OHKO") || f.contains("hits"), "{f}");
        let tackle = dex.move_id("MOVE_TACKLE");
        let ft = ko_fact(&dex, &t, sq, 13, 0, tackle, geodude, false);
        assert!(
            !ft.starts_with("OHKO"),
            "Tackle does not OHKO a Geodude: {ft}"
        );
        assert!(ft.contains("95 % acc"));
        let withdraw = dex.move_id("MOVE_WITHDRAW");
        assert_eq!(ko_fact(&dex, &t, sq, 13, 0, withdraw, geodude, false), "");
        let sp = speed_fact(&dex, &t, sq, 13, 0, geodude);
        assert_eq!(sp, "outspeeds", "Geodude base 20 speed");
        // Torrent (x1.5 Water power, pokemon.c:2500-2501) turns Colton's Weedle from 2 hits into 1.
        let colton = dex.fight("TRAINER_BUG_CATCHER_COLTON");
        let weedle = &colton.full[1];
        let both = ko_fact_both(&dex, &t, sq, 13, 1, wg, weedle);
        assert!(both.contains("in Torrent"), "{both}");
        assert_eq!(
            ko_fact_both(&dex, &t, sq, 13, 1, tackle, weedle),
            ko_fact(&dex, &t, sq, 13, 1, tackle, weedle, false)
        );
        // Onix's hardest hit is Rock Tomb, and a crit does more.
        let (mv, hi, crit) = worst_hit(&dex, &t, sq, 12, 0, &brock.full[1]).unwrap();
        assert_eq!(mv, "MOVE_ROCK_TOMB");
        assert!(crit > hi && hi > 0, "{hi} {crit}");
    }
}
