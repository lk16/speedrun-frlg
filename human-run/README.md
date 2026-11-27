# human-run: what is here and how to read it

The task is the plan a *human* follows to beat the FireRed/LeafGreen Elite Four Round 2 world record
(WR 3:25:25). The objective is the expected hours of play until a sub-WR time, counted from power-on
until a reset or the end of the run. A death resets the attempt.

## Approach since 2026-11-27: an observable-rule playbook

The plan is a list of "if this, then that" rules whose conditions a human can observe. Examples: which
wild Pokémon appeared; our exact HP; the foe's HP bar colour and rough fraction; the timer; the
starter's stats. The actions are things a human can do: a move, an item, run, an optional trainer, a
route choice, a reset.

- `playbook.json` (machine-readable, to be built) is the plan. One Rust engine runs it in both the
  emulator controller (the truth) and the fast simulator (checked against the controller). The engine
  sees only what the human sees: no full-knowledge policy, no lookahead.
- `playbook.md` is generated from `playbook.json` and is the published route document.

The decisions, open work and the first deliverable (power-on to Misty, LeafGreen, Squirtle) are in
`NEXT.md`.

## Still-valid material

| Path | What |
| --- | --- |
| `PROMPT.md` | the original brief (pending a rewrite for the playbook approach; see its banner) |
| `NEXT.md` | the handoff: current state and next steps |
| `journal/` | session notebooks (see `journal/README.md` for which entries describe the old approach) |
| `video-analysis/` | Main97's WR video and streams, analysed (method, findings, timestamps) |
| `calibration.md` | tier-1 (libmgba) measurements of encounters and fights |
| `forced-audit.md` | which trainers the route cannot walk around (sight-cone audit) |
| `battle-analysis.md` | win probability of a lone carry in every big fight (old battle model; facts, not a plan) |
| `VIDEO.md` | how a played attempt is rendered as a review video |
| `data/` | `dex.json` (species, wild tables, trainers; `tools/gen_dex.py`), `pathenc.json`, `flydist.json`, `encounter-seed/`, starter-manip tables (`docs/tricks/starter-manip.md`) |
| `tools/` | decomp-derived data and audits (`gen_dex.py`, `add_natures.py`, `pathenc.py`, `flydist.py`, `forced.py`, `mansion.py`, `silph_audit.py`, `audit_all.py`), RNG scans (`wild_seed_scan.py`, `encounter_seed_scan.py`, `starter_scan.c`, `analyze_sweep.py`), played-run calibration (`cal_battles.py`, `cal_decompose.py`, `cal_windows.py`, `cal_hits.py`, `c1_turns.py`, `fit_starters.py`), `scores.py` (the scores ledger) |
| `walk-regress.json` | walker regression cases (`crates/frlg-human/src/play/walk_check.rs`) |
| `plans/` | legacy: only the old plans that code and tests still load (`plans/README.md`) |
| `scores.jsonl`, `scores-archive/` | the old approach's evaluation ledger, kept as history |

Code: `crates/frlg-human` (simulator `sim.rs`, battle engine `battle.rs`, emulator controller `src/play/`).
Most of it was written for the old approach. Its cleanup is on the list in `NEXT.md`.
