#!/usr/bin/env python3
"""The controller's logistics in one played run, per playbook section, as human-readable lines.

usage: logistics.py <run dir> [--playbook playbook.json] [--from <section id>] [--write]

Reads `<run>/events.jsonl` (the controller's `decision` and `catch` events) and cuts it at the
checkpoints that end the playbook's sections. Prints, per section, what the controller did on the
way that the playbook does not decide: moves taught and forgotten (TMs, HMs, level-ups), purchases and
sales, Rare Candies, gifts, trades, evolutions, PC deposits, key items. These are seed-specific (what
was caught decides the trades), so a section's `logistics` say which run they come from.

`--write` puts the lines into `sections/<id>.json` (`logistics`) for every section past Misty that is
in the run; then run `tools/assemble.py` and `frlg-human playbook-render`. Standard library only.
"""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent  # human-run/playbook

KEEP = [
    r" forgets \w+ for \w+",
    r"^taught ",
    r"^bought \d+ ",
    r"^sold ",
    r"hidden Rare Candy .*picked up",
    r"^Rare Candy on the carry",
    r"^(trade|gift) \w+: obtained",
    r" -> \w+: evolved",
    r"^deposited ",
    r"^got HM",
    r"^Safari: ",
    r"^Warden: ",
    r"^Mansion B1F: ",
    r"TM28 x1",
    r"Master Ball",
]

SMALL = {"of", "the", "for", "to", "in", "on", "at", "and"}


def pretty_token(tok):
    """`SUPER_POTION` -> `Super Potion`; TM/HM numbers and short words stay."""
    if re.fullmatch(r"(TM|HM)\d\d|B?\d+F", tok):
        return tok
    if re.fullmatch(r"[A-Z][A-Z0-9_]{2,}", tok):
        tok = re.sub(r"^(MAP|ITEM|SPECIES|MOVE)_", "", tok)
        words = tok.split("_")
        return " ".join(w.capitalize() if i == 0 or w.lower() not in SMALL else w.lower()
                        for i, w in enumerate(words))
    return tok


def pretty(text):
    text = re.sub(r"\(plan [^)]*\)", "", text)
    text = re.sub(r"\(¥\d+ left\)|\(¥\d+ now\)", "", text)
    text = re.sub(r"[A-Z][A-Z0-9_]{2,}", lambda m: pretty_token(m.group(0)), text)
    text = text.replace("¥", "$")
    return re.sub(r"\s+", " ", text).replace(" :", ":").strip().rstrip(".")


def main(argv):
    if not argv or argv[0].startswith("--"):
        print(__doc__)
        return 2
    run = Path(argv[0])
    pbp = Path(argv[argv.index("--playbook") + 1]) if "--playbook" in argv else HERE / "playbook.json"
    pb = json.loads(pbp.read_text(encoding="utf-8"))
    base = json.loads((HERE / "p7-misty.json").read_text(encoding="utf-8"))
    past = {s["id"] for s in pb["sections"][len(base["sections"]):]}
    until = {s["until"]: s["id"] for s in pb["sections"]}
    out = {}
    cur = None
    lines = []
    for l in open(run / "events.jsonl", encoding="utf-8"):
        e = json.loads(l)
        t = e.get("text", "")
        if e.get("kind") == "decision" and t.startswith("checkpoint "):
            name = t.split()[1]
            if name in until:
                out[until[name]] = lines
                lines = []
            continue
        if e.get("kind") not in ("decision", "catch"):
            continue
        if any(re.search(p, t) for p in KEEP):
            p = pretty(t)
            if not lines or lines[-1] != p:
                lines.append(p)
    tag = run.name
    for s in pb["sections"]:
        if s["id"] not in out or s["id"] not in past:
            continue
        print(f"## {s['id']} (to {s['until']})")
        for x in out[s["id"]]:
            print(f"  - {x}")
        if "--write" in argv and out[s["id"]]:
            p = HERE / "sections" / f"{s['id']}.json"
            sec = json.loads(p.read_text(encoding="utf-8"))
            sec["logistics"] = [f"As played in {tag} (the controller, seed-specific):"] + out[s["id"]]
            p.write_text(json.dumps(sec, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
