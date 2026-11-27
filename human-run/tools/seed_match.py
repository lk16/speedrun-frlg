#!/usr/bin/env python3
"""Which wild-encounter seeds reproduce an observed per-map encounter pattern (video-analysis
`main97-target-frame.md`).

The model is `encounter_seed_scan.py`'s (decompiled/src/wild_encounter.c:707-776, the private LCG
:661-671): a path of encounter-tile checks, the two global gates as independent coin flips. Here the
path is cut into segments at every map load (each Route 1 crossing, Route 2, Viridian Forest), and
the likelihood of a seed is P(hits in segment i == observed[i] for every i).

Species and level do NOT identify the seed: the slot roll and the level roll use the global
`Random()` (wild_encounter.c:73,172), not the private LCG, so they depend on the frame the step
lands on. Only the *number and position* of the encounters carry the seed.

Subcommands
  segs <path.json>                         list the path's segments (map, encounter-tile checks)
  match <path.json> <pattern> <out.tsv> [procs]
                                           P(pattern | seed) for every u16 seed, sorted descending.
                                           pattern: comma list of hit counts per segment, '*' = any,
                                           e.g. '0,0,1,*,0'.
  frames <match.tsv> <title.tsv> [lo hi]   the title frames whose seed scores, in [lo, hi)
"""
import json
import sys
from multiprocessing import Pool

sys.path.insert(0, __file__.rsplit("/", 1)[0])
from encounter_seed_scan import RATE, P_BYPASS, P_GATE, min_steps, nxt, hit  # noqa: E402


def segments(p):
    """[(name, events)] cut at map loads; trainer-battle resets stay inside their segment."""
    segs = []
    for s in p:
        if s["kind"] == "reset":
            if s["why"].startswith("map "):
                segs.append([s["why"][4:], [("reset",)]])
            elif segs:
                segs[-1][1].append(("reset",))
            continue
        if not segs:
            segs.append(["start", []])
        rate = RATE.get(s["map"])
        if s["land"] and rate is not None:
            segs[-1][1].append(("tile", rate, s["beh"]))
        else:
            segs[-1][1].append(("prev", s["beh"]))
    # keep only segments with encounter tiles, but carry the others' prev updates along
    out = []
    pending = []
    for name, ev in segs:
        if any(e[0] == "tile" for e in ev):
            out.append((name, pending + ev))
            pending = []
        else:
            pending += [e for e in ev if e[0] != "reset"]
    return out


def seg_like(segs, pattern, seed):
    """P(pattern) from wild state `seed`. State: (rng, buff, steps, prev) -> prob."""
    states = {(seed, 0, 0, None): 1.0}
    for (name, ev), want in zip(segs, pattern):
        # per-segment hit counter in the state
        st = {(x, b, c, pv, 0): pr for (x, b, c, pv), pr in states.items()}
        cap = 99 if want is None else want
        for e in ev:
            ns = {}

            def add(k, pr):
                ns[k] = ns.get(k, 0.0) + pr

            for (x, b, c, pv, h), pr in st.items():
                if e[0] == "reset":
                    add((x, 0, 0, pv, h), pr)
                    continue
                if e[0] == "prev":
                    add((x, b, c, e[1], h), pr)
                    continue
                _, rate, beh = e
                ms = min_steps(rate)
                branches = []
                if c >= ms:
                    branches.append((c, pr))
                else:
                    add((x, b, c + 1, beh, h), pr * (1 - P_BYPASS))
                    branches.append((c + 1, pr * P_BYPASS))
                for c2, p2 in branches:
                    if pv is not None and pv != beh:
                        add((x, b, c2, beh, h), p2 * (1 - P_GATE))
                        p2 *= P_GATE
                    x2 = nxt(x)
                    if hit(x2, rate, b):
                        if h + 1 <= cap:
                            add((x2, 0, 0, beh, h + 1), p2)
                    else:
                        add((x2, b + rate, c2, beh, h), p2)
            st = ns
            if not st:
                return 0.0
        states = {}
        for (x, b, c, pv, h), pr in st.items():
            if want is None or h == want:
                k = (x, b, c, pv)
                states[k] = states.get(k, 0.0) + pr
        if not states:
            return 0.0
    return sum(states.values())


_S = None
_P = None


def _init(segs, pattern):
    global _S, _P
    _S, _P = segs, pattern


def _job(seed):
    return seed, seg_like(_S, _P, seed)


def parse_pattern(s):
    return [None if v == "*" else int(v) for v in s.split(",")]


def main():
    a = sys.argv[1:]
    if a[0] == "segs":
        for name, ev in segments(json.load(open(a[1]))):
            print(name, sum(e[0] == "tile" for e in ev), "encounter-tile checks,",
                  sum(e[0] == "reset" for e in ev) - 1, "battle resets")
    elif a[0] == "match":
        segs = segments(json.load(open(a[1])))
        pat = parse_pattern(a[2])
        assert len(pat) == len(segs), f"pattern has {len(pat)} entries, path has {len(segs)} segments"
        procs = int(a[4]) if len(a) > 4 else 12
        with Pool(procs, initializer=_init, initargs=(segs, pat)) as pool:
            res = pool.map(_job, range(65536), chunksize=128)
        res.sort(key=lambda r: -r[1])
        with open(a[3], "w") as f:
            f.write("wild_state\tlik\n")
            for s, l in res:
                f.write(f"{s}\t{l:.6g}\n")
        tot = sum(l for _, l in res)
        print(f"sum of likelihoods {tot:.2f} (prior-weighted share of seeds); top 10:")
        for s, l in res[:10]:
            print(f"  {s}\t{l:.4f}")
    elif a[0] == "frames":
        lik = {}
        for line in open(a[1]):
            v = line.split()
            if v[0] != "wild_state":
                lik[int(v[0])] = float(v[1])
        lo, hi = (int(a[3]), int(a[4])) if len(a) > 4 else (0, 10 ** 9)
        for line in open(a[2]):
            v = line.split()
            if v[0].startswith("#") or v[0] == "d":
                continue
            d = int(v[0])
            if lo <= d < hi and v[1] == "1":
                print(d, v[3], f"{lik.get(int(v[3]), 0):.4f}")


if __name__ == "__main__":
    main()
