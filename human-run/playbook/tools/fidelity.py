#!/usr/bin/env python3
"""Group `frlg-human pbfid` lines (one per played fight) and compare the emulator with the simulator.

usage: fidelity.py <pbfid.jsonl> [--by trainer|start]

For each group (source run x trainer, the source run being the played attempt whose checkpoint the
emulator samples resumed from), prints the emulator's win rate over its samples with the binomial
standard error, the simulator's win rate from the same starting states (each sample's state replayed
`--n` times), and both mean turn counts and HP left. `ok` marks a simulator rate inside the emulator's
2-sigma band (the acceptance of the fidelity task, DESIGN.md "Fidelity").
"""
import collections
import json
import math
import sys


def main():
    path = sys.argv[1]
    by = sys.argv[sys.argv.index('--by') + 1] if '--by' in sys.argv else 'start'
    groups = collections.defaultdict(list)
    for line in open(path):
        line = line.strip()
        if not line.startswith('{'):
            continue
        r = json.loads(line)
        name = r['dir'].rsplit('/', 1)[-1]
        src = '-'.join(name.split('-')[:3])
        key = r['trainer'] if by == 'trainer' else f"{src} {r['trainer']}"
        groups[key].append(r)
    print(f"{'group':52} {'n':>4} {'emu win':>9} {'±2se':>6} {'sim win':>8} {'emu t':>6} {'sim t':>6} "
          f"{'emu hp':>7} {'sim hp':>7} {'emu pot':>7} {'sim pot':>7}")
    tot = [0, 0.0, 0.0]
    for k in sorted(groups):
        v = groups[k]
        n = len(v)
        pe = sum(r['emu']['won'] for r in v) / n
        ps = sum(r['sim']['win'] for r in v) / n
        # The emulator's sampling error, with a floor of one event in n (a 0/n or n/n rate).
        p_ = min(max(pe, 0.5 / n), 1 - 0.5 / n)
        se = math.sqrt(p_ * (1 - p_) / n)
        te = sum(r['emu']['turns'] for r in v) / n
        ts = sum(r['sim']['turns'] for r in v) / n
        won = [r for r in v if r['emu']['won']]
        he = sum(r['emu']['hp'] for r in won) / len(won) if won else float('nan')
        hs_v = [r['sim']['hp_won'] for r in v if r['sim']['hp_won'] is not None]
        hs = sum(hs_v) / len(hs_v) if hs_v else float('nan')
        poe = sum(r['emu']['potions'] for r in v) / n
        pos = sum(r['sim']['potions'] for r in v) / n
        ok = 'ok' if abs(ps - pe) <= 2 * se else 'OFF'
        print(f"{k:52} {n:4} {pe:9.3f} {2 * se:6.3f} {ps:8.3f} {te:6.1f} {ts:6.1f} {he:7.1f} {hs:7.1f} "
              f"{poe:7.2f} {pos:7.2f} {ok}")
        tot[0] += n
        tot[1] += n * pe
        tot[2] += n * ps
    if tot[0]:
        print(f"all: n {tot[0]}, emu win {tot[1] / tot[0]:.3f}, sim win {tot[2] / tot[0]:.3f}")


if __name__ == '__main__':
    main()
