# Legacy plans (old approach): do not build on these

These are parameter blocks for the **old** approach: a simulator and controller driven by a hidden,
full-knowledge policy with lookahead. On 2026-11-27 human-run switched to a **playbook**: a
machine-readable list of observable "if this, then that" rules (`playbook.json`), from which the
human route document (`playbook.md`) is generated. See `../NEXT.md`.

The four files left here exist only because code and tests still load them:

| File | Loaded by |
| --- | --- |
| `CURRENT` -> `2013-death-resets.md` | `crates/frlg-human/src/play/cli.rs` (default `--plan`) |
| `1122-lgdescent.md` | `crates/frlg-human/tests/{dex_rules,battle_bridge}.rs`, `src/play/battle_test.rs` |
| `1211-cerulean-potions.md` | `crates/frlg-human/tests/fight_lists.rs` |

Every other old plan (about 1000) was removed in the 2026-11-27 cleanup; git history has them.
Remove these too once the code no longer needs them.
