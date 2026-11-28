#!/usr/bin/env python3
"""Group `frlg-human pbfid` lines (one per played fight) and compare the emulator with the simulator.

usage: fidelity.py <pbfid.jsonl> [--by trainer|start]

Wild lines (`pbfid --wild`, trainer "WILD <species> <section>") also compare the catch rate and balls thrown.

For each group (source run x trainer, the source run being the played attempt whose checkpoint the
emulator samples resumed from), prints the emulator's win rate over its samples with its 95 % Wilson
score interval, the simulator's win rate from the same starting states (each sample's state replayed
`--n` times), and both mean turn counts, HP left after a win and Potions used. `ok` marks a simulator
rate inside the emulator's interval (the acceptance of the fidelity task, DESIGN.md "Fidelity"). Wilson
rather than the normal band: most rates sit near 1, where a 30/30 sample still allows 0.89.
"""
import collections
import json
import math
import sys


def wilson(p, n, z=1.96):
    d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return c - h, c + h


def main():
    path = sys.argv[1]
    by = sys.argv[sys.argv.index('--by') + 1] if '--by' in sys.argv else 'start'
    groups = collections.defaultdict(list)
    seen = set()
    dups = 0
    for line in open(path):
        line = line.strip()
        if not line.startswith('{'):
            continue
        r = json.loads(line)
        name = r['dir'].rsplit('/', 1)[-1]
        src = '-'.join(name.split('-')[:3])
        # Played runs that share a checkpoint (p3-sN resumed from p2-sN's prefix) give the same sample for
        # the same seed: count it once.
        seed = name.rsplit('-s', 1)[-1]
        fp = (seed, r['trainer'], r['level'], r['hp0'], r['max_hp0'], r['potions0'], tuple(r['moves0']),
              json.dumps(r['emu'], sort_keys=True))
        if fp in seen:
            dups += 1
            continue
        seen.add(fp)
        key = r['trainer'] if by == 'trainer' else f"{src} {r['trainer']}"
        groups[key].append(r)
    print(f"{'group':48} {'n':>4} {'emu win':>8} {'95% CI':>12} {'sim win':>8} {'emu t':>6} {'sim t':>6} "
          f"{'emu hp':>7} {'sim hp':>7} {'emu pot':>7} {'sim pot':>7}")
    tot = [0, 0.0, 0.0]
    for k in sorted(groups):
        v = groups[k]
        n = len(v)
        pe = sum(r['emu']['won'] for r in v) / n
        ps = sum(r['sim']['win'] for r in v) / n
        lo, hi = wilson(pe, n)
        te = sum(r['emu']['turns'] for r in v) / n
        ts = sum(r['sim']['turns'] for r in v) / n
        won = [r for r in v if r['emu']['won']]
        he = sum(r['emu']['hp'] for r in won) / len(won) if won else float('nan')
        hs_v = [r['sim']['hp_won'] for r in v if r['sim']['hp_won'] is not None]
        hs = sum(hs_v) / len(hs_v) if hs_v else float('nan')
        poe = sum(r['emu']['potions'] for r in v) / n
        pos = sum(r['sim']['potions'] for r in v) / n
        ok = "ok" if lo - 1e-9 <= ps <= hi + 1e-9 else "OFF"
        extra = ''
        if 'caught' in v[0]['emu']:
            # Wild battles: the catch rate (emulator interval, simulator) and balls per battle.
            ce = sum(r['emu']['caught'] for r in v) / n
            cs = sum(r['sim']['caught'] for r in v) / n
            clo, chi = wilson(ce, n)
            be = sum(r['emu']['balls'] for r in v) / n
            bs = sum(r['sim']['balls'] for r in v) / n
            cok = "ok" if clo - 1e-9 <= cs <= chi + 1e-9 else "OFF"
            extra = f"  caught emu {ce:.3f} ({clo:.3f}-{chi:.3f}) sim {cs:.3f} {cok}, balls {be:.2f} / {bs:.2f}"
        print(f"{k:48} {n:4} {pe:8.3f} {lo:6.3f}-{hi:5.3f} {ps:8.3f} {te:6.1f} {ts:6.1f} {he:7.1f} {hs:7.1f} "
              f"{poe:7.2f} {pos:7.2f} {ok}{extra}")
        tot[0] += n
        tot[1] += n * pe
        tot[2] += n * ps
    if tot[0]:
        print(f"all: n {tot[0]} ({dups} duplicate samples dropped), emu win {tot[1] / tot[0]:.3f}, "
              f"sim win {tot[2] / tot[0]:.3f}")


if __name__ == '__main__':
    main()
