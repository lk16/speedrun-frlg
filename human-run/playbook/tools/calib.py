#!/usr/bin/env python3
"""Per-stage timing of played tier-1 runs, for the playbook simulator's `calib.json`.

usage: calib.py <run dir>... [--until misty]

For each run (a controller output dir with checkpoints.jsonl and events.jsonl) and each stage
(checkpoint to checkpoint): total seconds; battle seconds measured from a battle's first action
menu to its "battle over" event; action menus answered; wild battles; balls thrown; catches. The
base of a stage is total minus battle seconds, minus `wild_s` per wild battle and the catch
extras (the simulator adds those back with the same constants). Prints one JSON object.
Standard library only.
"""
import json
import sys

FPS = 59.7275


def load(path):
    with open(path) as f:
        return [json.loads(line) for line in f if line.strip()]


def run_stats(d, until):
    cps = load(f"{d}/checkpoints.jsonl")
    ev = load(f"{d}/events.jsonl")
    # The surviving branch: the last checkpoint of each name wins.
    order, frames = [], {}
    for c in cps:
        if c["name"] not in frames:
            order.append(c["name"])
        frames[c["name"]] = c["frame"]
    out = []
    battles = []  # (first menu frame, over frame, menus, wild, throws, caught, trainer)
    cur = None
    for e in ev:
        k, t, fr = e["kind"], e["text"], e["frame"]
        if k == "rollback":
            cur = None
            continue
        if cur is None and (("turn 1:" in t and k in ("battle", "playbook")) or
                            (k == "catch" and t.startswith("throw 1")) or
                            (k == "catch" and t.startswith("weaken"))):
            cur = {"first": fr, "menus": 0, "wild": False, "throws": 0, "caught": False, "trainer": None}
        if k == "encounter" or (k == "playbook" and t.startswith("wild ")):
            cur = {"first": None, "menus": 0, "wild": True, "throws": 0, "caught": False,
                   "trainer": None, "start": fr}
            continue
        if "sends out" in t and k == "battle":
            cur = {"first": None, "menus": 0, "wild": False, "throws": 0, "caught": False,
                   "trainer": t.split(" sends out")[0], "start": fr}
        if cur is None:
            continue
        if (k == "playbook" and t.startswith("turn ")) or (k == "battle" and t.startswith("turn ")):
            cur["menus"] += 1
            if cur["first"] is None:
                cur["first"] = fr
        if k == "catch" and t.startswith("throw"):
            cur["throws"] += 1
            cur["menus"] += 1 if not any(x in t for x in ()) else 0
            if cur["first"] is None:
                cur["first"] = fr
        if k == "battle" and t.startswith("battle over"):
            cur["over"] = fr
            cur["caught"] = "Caught" in t
            n = e["nums"].get("turns")
            if n is not None:
                cur["menus"] = n
            if cur["first"] is None:
                cur["first"] = cur.get("start", fr)
            battles.append(cur)
            cur = None
    prev = 0
    for name in order:
        f = frames[name]
        if f < prev:
            continue
        bs = [b for b in battles if prev <= b["over"] <= f]
        out.append({
            "stage": name,
            "s": (f - prev) / FPS,
            "battle_s": sum(b["over"] - b["first"] for b in bs) / FPS,
            "menus": sum(b["menus"] for b in bs),
            "wild": sum(1 for b in bs if b["wild"]),
            "wild_intro_s": sum((b["first"] - b["start"]) for b in bs if b["wild"] and "start" in b) / FPS,
            "throws": sum(b["throws"] for b in bs),
            "caught": sum(1 for b in bs if b["caught"]),
            "trainers": [b["trainer"] for b in bs if b["trainer"]],
        })
        prev = f
        if name == until:
            break
    return out


def main():
    args = sys.argv[1:]
    until = "misty"
    if "--until" in args:
        i = args.index("--until")
        until = args[i + 1]
        del args[i:i + 2]
    runs = {d: run_stats(d, until) for d in args}
    tot_b = sum(x["battle_s"] for r in runs.values() for x in r)
    tot_m = sum(x["menus"] for r in runs.values() for x in r)
    w = [x for r in runs.values() for x in r if x["wild"]]
    print(json.dumps({
        "runs": runs,
        "turn_s": tot_b / max(tot_m, 1),
        "wild_intro_s": sum(x["wild_intro_s"] for x in w) / max(sum(x["wild"] for x in w), 1),
    }, indent=1))


if __name__ == "__main__":
    main()
