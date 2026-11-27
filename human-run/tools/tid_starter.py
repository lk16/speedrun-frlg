#!/usr/bin/env python3
"""Squirtle targets by trainer ID (human-run/video-analysis/main97-tid-starter.md).

The visible ID No. is the u16 that seeds gRngValue at the player naming screen's exit
(src/naming_screen.c:716-723, src/main.c:264-270, src/new_game.c:54-58). The starter's PID and IVs
are the next four Random() calls at the creation index (src/pokemon.c:1778,1836-1852). Main97's
overlay FRAME n means: PID low = the n-th Random() after seeding (509 of 510 readings, see the doc).

    tid_starter.py tid <TID> [lo hi]        targets for one TID (FRAME, nature, IVs), earliest first
    tid_starter.py stats [lo hi]            over all 65536 TIDs: P(no target in [lo, hi]) ("dead ID"),
                                            distribution of the earliest target FRAME
    tid_starter.py rank <readings.jsonl>    for each reading with a TID match: rank of its FRAME among
                                            that TID's targets
    Any command takes --nat Rash,Mild --min HP=5,ATK=8,DEF=5,SPA=30,SPE=22 to change the rule.

Target rule (Main97's, inferred from his 467 Rash/Mild/Modest box readings, an external claim):
nature Rash, Mild or Modest, SpA IV >= 30, Spe IV >= 22. Window: FRAME 8110..11807 (his range).
"""
import json
import sys

A, C, M = 1103515245, 24691, 1 << 32
NATURES = ["Hardy", "Lonely", "Brave", "Adamant", "Naughty", "Bold", "Docile", "Relaxed", "Impish",
           "Lax", "Timid", "Hasty", "Serious", "Jolly", "Naive", "Modest", "Mild", "Quiet", "Bashful",
           "Rash", "Calm", "Gentle", "Sassy", "Careful", "Quirky"]
LO, HI = 8110, 11807
GOOD = ["Rash", "Mild", "Modest"]
MINS = {"SPA": 30, "SPE": 22}


def jump(n):
    """(a, c) with LCG^n(x) = a*x + c mod 2^32."""
    a, c, ra, rc = A, C, 1, 0
    while n:
        if n & 1:
            ra, rc = (ra * a) % M, (rc * a + c) % M
        a, c = (a * a) % M, (c * a + c) % M
        n >>= 1
    return ra, rc


def mon_at(s):
    """s = state before the PID-low call -> (nature, ivs, next state)."""
    s1 = (A * s + C) % M
    s2 = (A * s1 + C) % M
    s3 = (A * s2 + C) % M
    s4 = (A * s3 + C) % M
    pid = ((s2 >> 16) << 16) | (s1 >> 16)
    w1, w2 = s3 >> 16, s4 >> 16
    iv = {"HP": w1 & 31, "ATK": (w1 >> 5) & 31, "DEF": (w1 >> 10) & 31,
          "SPE": w2 & 31, "SPA": (w2 >> 5) & 31, "SPD": (w2 >> 10) & 31}
    return NATURES[pid % 25], iv, s1


def ok(nature, iv):
    return nature in GOOD and all(iv[k] >= v for k, v in MINS.items())


def parse_rule(a):
    """--nat Rash,Mild  --min HP=5,ATK=8,DEF=5,SPA=30,SPE=22 (defaults: the lenient rule above)."""
    global GOOD, MINS
    if "--nat" in a:
        i = a.index("--nat")
        GOOD = a[i + 1].split(",")
        del a[i:i + 2]
    if "--min" in a:
        i = a.index("--min")
        MINS = {k: int(v) for k, v in (x.split("=") for x in a[i + 1].split(","))}
        del a[i:i + 2]
    return a


def targets(tid, lo=LO, hi=HI, first_only=False):
    ja, jc = jump(lo - 1)
    s = (ja * tid + jc) % M
    out = []
    for f in range(lo, hi + 1):
        n, iv, s = mon_at(s)
        if ok(n, iv):
            out.append((f, n, iv))
            if first_only:
                break
    return out


def main():
    a = parse_rule(sys.argv[1:])
    if a[0] == "tid":
        lo, hi = (int(a[2]), int(a[3])) if len(a) > 3 else (LO, HI)
        for f, n, iv in targets(int(a[1]), lo, hi):
            print(f, n, "/".join(str(iv[k]) for k in ("HP", "ATK", "DEF", "SPA", "SPD", "SPE")))
    elif a[0] == "stats":
        lo, hi = (int(a[1]), int(a[2])) if len(a) > 2 else (LO, HI)
        # One pass over the window per TID is 65536 * 3700 steps: too slow in Python. Instead walk
        # the stream once per TID only until the first target (mean ~ 1/p ~ 330 steps).
        firsts = []
        dead = 0
        for tid in range(65536):
            t = targets(tid, lo, hi, first_only=True)
            if t:
                firsts.append(t[0][0] - lo)
            else:
                dead += 1
        firsts.sort()
        q = lambda p: firsts[int(p * (len(firsts) - 1))]
        print(json.dumps({"rule": [GOOD, MINS], "window": [lo, hi], "dead_ids": dead, "p_dead": dead / 65536,
                          "first_target_offset_quantiles": {p: q(p) for p in (0.1, 0.25, 0.5, 0.75, 0.9, 0.99)},
                          "mean_first_offset": sum(firsts) / len(firsts)}))
    elif a[0] == "rank":
        for line in open(a[1]):
            r = json.loads(line)
            if not r.get("near") or r["nature"] not in GOOD:
                continue
            tid = r["near"][0]["tid"]
            fr = [t[0] for t in targets(tid, 8000, 12000)]
            rank = fr.index(r["frame"]) if r["frame"] in fr else None
            print(json.dumps({"stream": r["stream"], "t": r.get("t"), "tid": tid, "frame": r["frame"],
                              "nature": r["nature"], "outcome": r.get("outcome"), "role": r.get("role"),
                              "rank": rank, "targets": fr[:8]}))


if __name__ == "__main__":
    main()
