#!/usr/bin/env python3
"""Build `playbook.json` from the frozen power-on-to-Misty playbook plus the per-section fragments.

usage: assemble.py [--check] [--base p7-misty.json] [--out playbook.json]

Layout (`human-run/playbook/EXTEND.md`, "Work plan"): every section past Misty lives in its own files
so that parallel workstreams never edit the same JSON:

- `sections/top.json`: `{"name": ..., "scope_note": ...}`: the assembled playbook's name and the
  text that replaces the base's note starting with "Scope:".
- `sections/<id>.json`: one `Section` of `crates/frlg-human/src/playbook/schema.rs` (id, title, until,
  trainers, field, resets, shops, logistics, notes, controller_fallback, ...). It may carry a
  `"params": {...}` object: merged into the playbook's params (a name defined twice with two values is
  an error).
- `sections/<id>.enc.json` (optional): `{"sites": [...], "encounters": [...], "hunts": [...],
  "notes": [...], "params": {...}}`, the dex workstream's part of the same section. Its lists are
  appended to the section's; any other key is an error.

The sections are appended to the base in ORDER (the route order of the controller's stages). Only the
integrator (workstream A) runs this and commits the result; `frlg-human playbook-render` then
regenerates `playbook.md`. `--check` exits 1 when the committed `playbook.json` is not the assembly.
Standard library only.
"""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent  # human-run/playbook

# Section ids in route order (EXTEND.md section 3, the table "Sections").
ORDER = [
    "bill",
    "rocktunnel",
    "hideout",
    "tower",
    "koga",
    "blaine",
    "sevii1",
    "silph",
    "giovanni3",
    "victory",
    "league1",
    "postgame",
    "mewtwo",
    "league2",
]

ENC_KEYS = {"sites", "encounters", "hunts", "notes", "params"}


def load(p):
    with open(p, encoding="utf-8") as f:
        return json.load(f)


def merge_params(params, more, where):
    for k, v in more.items():
        if k in params and params[k] != v:
            sys.exit(f"{where}: param {k} = {v} conflicts with {params[k]}")
        params[k] = v


def assemble(base_path):
    pb = load(base_path)
    top = load(HERE / "sections" / "top.json")
    pb["name"] = top["name"]
    if "scope_note" in top:
        pb["notes"] = [top["scope_note"] if n.startswith("Scope:") else n for n in pb["notes"]]
    params = dict(pb.get("params", {}))
    ids = {s["id"] for s in pb["sections"]}
    for sid in ORDER:
        p = HERE / "sections" / f"{sid}.json"
        if not p.exists():
            sys.exit(f"missing fragment {p}")
        sec = load(p)
        if sec.get("id") != sid:
            sys.exit(f"{p}: id {sec.get('id')!r} is not {sid!r}")
        if sid in ids:
            sys.exit(f"{p}: section id {sid} defined twice")
        ids.add(sid)
        merge_params(params, sec.pop("params", {}), p)
        ep = HERE / "sections" / f"{sid}.enc.json"
        if ep.exists():
            enc = load(ep)
            bad = set(enc) - ENC_KEYS
            if bad:
                sys.exit(f"{ep}: keys {sorted(bad)} do not belong in an .enc.json")
            merge_params(params, enc.pop("params", {}), ep)
            for k, v in enc.items():
                sec[k] = sec.get(k, []) + v
        pb["sections"].append(sec)
    # The base's params keep their order; the fragments' follow in section order.
    pb["params"] = params
    return json.dumps(pb, indent=1, ensure_ascii=False) + "\n"


def main(argv):
    check = "--check" in argv
    args = [a for a in argv if a != "--check"]

    def opt(name, default):
        if name in args:
            return Path(args[args.index(name) + 1])
        return HERE / default

    base = opt("--base", "p7-misty.json")
    out = opt("--out", "playbook.json")
    text = assemble(base)
    if check:
        have = out.read_text(encoding="utf-8") if out.exists() else ""
        if have != text:
            print(f"{out} is not the assembly of {base} and sections/: run tools/assemble.py")
            return 1
        print(f"{out} is current")
        return 0
    out.write_text(text, encoding="utf-8")
    print(f"wrote {out}: {len(json.loads(text)['sections'])} sections")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
