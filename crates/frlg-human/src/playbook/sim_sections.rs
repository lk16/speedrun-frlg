//! `pbsim --sections-out <file>`: the simulated section end times of a playbook, for the review
//! video's splits (`frlg video --overlay ... --plan <playbook.json>` reads `<stem>.sim.json` next to
//! the playbook; `human-run/VIDEO.md`).
//!
//! The times are those of the simulated attempts that beat Misty (`Summary::sections`), so a played
//! split compares against a successful attempt's median there, not against the deaths and resets.
use serde_json::json;

use super::simx::Summary;
use super::Playbook;

/// The quantile `q` of a sorted sample (nearest rank, as `Summary::text` prints them).
fn q(v: &[f64], p: f64) -> f64 {
    v[((v.len() - 1) as f64 * p).round() as usize]
}

/// The file's JSON: `{"playbook", "attempts", "misty_beaten", "sections": [{"id", "until", "title",
/// "n", "p10", "p50", "p90"}]}`, in section order, seconds since New Game.
pub fn json(pb: &Playbook, s: &Summary) -> serde_json::Value {
    let sections: Vec<serde_json::Value> = s
        .sections
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(id, v)| {
            let mut v = v.clone();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let sec = pb.sections.iter().find(|x| &x.id == id);
            json!({
                "id": id,
                "until": sec.map(|x| x.until.as_str()),
                "title": sec.map(|x| x.title.as_str()),
                "n": v.len(),
                "p10": q(&v, 0.1),
                "p50": q(&v, 0.5),
                "p90": q(&v, 0.9),
            })
        })
        .collect();
    json!({
        "playbook": pb.name,
        "attempts": s.n,
        "misty_beaten": s.done,
        "sections": sections,
    })
}

pub fn write(path: &str, pb: &Playbook, s: &Summary) {
    let text = serde_json::to_string_pretty(&json(pb, s)).unwrap();
    std::fs::write(path, text + "\n").unwrap_or_else(|e| panic!("{path}: {e}"));
    eprintln!("wrote {path}");
}
