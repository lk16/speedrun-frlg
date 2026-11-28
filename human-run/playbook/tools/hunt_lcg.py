#!/usr/bin/env python3
"""The wild-encounter LCG in played hunts (DESIGN.md phase 11). Standard library only.

usage: hunt_lcg.py index <run dir>... [--stages s1,s2]   the LCG index from the setup seed at each checkpoint
       hunt_lcg.py validate <run dir>...                  every played hunt: the encounter checks the controller
                                                          counted against the model's, from the index read at the
                                                          hunt's checkpoint
       hunt_lcg.py expect <index>... [--rate 21]           expected checks and encounters to a 35 % species

The model (`decompiled/src/wild_encounter.c`): the rate test draws from a private LCG
(`sWildEncounterData.rngState`, `ISO_RANDOMIZE2`, `:302-307,661-671`, `include/random.h:20`) seeded once at the
title exit, so a test's outcome depends only on how many tests came before it. Each check on a grass tile:
the cooldown (`8 - rate / 10` checks after a battle, passed early on `Random() % 100 < 5`, `:707-755`), the 60 %
gate when the tile's behaviour differs from the last (`:348-353,371`), then the test, `rate * 16 + buff * 16 / 200`
against `WildEncounterRandom() % 1600`; a miss adds the rate to the buff (`:778-784`), a battle resets both. The
index is read from the checkpoint savestates with `frlg-human play-inspect` (it prints `index from 51591`).
"""
import glob
import json
import os
import random
import re
import statistics as st
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, '..', '..', '..'))
BIN = os.path.join(REPO, 'target', 'release', 'frlg-human')
PB = os.path.join(REPO, 'human-run', 'playbook', 'playbook.json')
SEED = 51591
M = 1103515245


def seq(n, seed=SEED):
    out, x = [], seed
    for _ in range(n):
        x = (x * M + 12345) & 0xFFFFFFFF
        out.append((x >> 16) % 1600)
    return out


SEQ = seq(20000)


def index_at(state):
    r = subprocess.run([BIN, 'play-inspect', '--playbook', PB, state], capture_output=True, text=True,
                       cwd=REPO, timeout=300)
    m = re.search(r'index from 51591: Some\((\d+)\)', r.stdout)
    return int(m.group(1)) if m else None


def states_dir(run):
    art = os.environ.get('FRLG_ARTIFACTS', '')
    return os.path.join(art, 'states', 'human-play', os.path.basename(run.rstrip('/')))


def checks(i0, enc, rng, rate=21):
    """One draw of the gates: checks until the `enc`-th encounter from index i0, after a battle or map load."""
    cd = 0 if rate >= 80 else 8 if rate < 10 else 8 - rate // 10
    idx, since, buff, n, got = i0, 0, 0, 0, 0
    while got < enc:
        n += 1
        if n == 1 and rng.random() >= 0.60:
            continue
        if since < cd:
            since += 1
            if rng.random() >= 0.05:
                continue
        v = SEQ[idx]
        idx += 1
        if v < min(rate * 16 + buff * 16 // 200, 1600):
            got, since, buff = got + 1, 0, 0
        else:
            buff += rate
    return n


def hunts(run):
    """The run's hunts: (after, site, encounters, controller steps, why)."""
    out, cur = [], None
    for line in open(os.path.join(run, 'events.jsonl')):
        e = json.loads(line)
        t = e.get('text', '')
        if e.get('kind') == 'playbook' and t.startswith('hunt at ') and 'up to' in t:
            cur = {'site': e['nums']['site'], 'enc': 0, 'frame': e['frame']}
        elif cur and e.get('kind') == 'playbook' and t.startswith('wild '):
            cur['enc'] += 1
        elif cur and e.get('kind') == 'decision' and t.startswith('hunt at ') and ' done (' in t:
            cur.update(steps=e['nums'].get('steps'), why=e['nums'].get('why'))
            out.append(cur)
            cur = None
    return out


def last_state_before(run, frame):
    best = None
    for f in glob.glob(os.path.join(states_dir(run), '*.state')):
        fr = int(os.path.basename(f).split('-')[0])
        if fr <= frame and (best is None or fr > best[0]):
            best = (fr, f)
    return best[1] if best else None


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    cmd, rest = argv[0], argv[1:]
    if cmd == 'index':
        stages = None
        if '--stages' in rest:
            i = rest.index('--stages')
            stages = rest[i + 1].split(',')
            rest = rest[:i] + rest[i + 2:]
        for run in rest:
            row = {}
            for f in sorted(glob.glob(os.path.join(states_dir(run), '*.state'))):
                name = os.path.basename(f)[8:-6]
                if stages is None or name in stages:
                    row[name] = index_at(f)
            print(json.dumps({'run': os.path.basename(run.rstrip('/')), 'index': row}))
        return 0
    if cmd == 'validate':
        rng = random.Random(5)
        rows = []
        for run in rest:
            for h in hunts(run):
                if h.get('why') != 'complete' or h['enc'] == 0:
                    continue
                sf = last_state_before(run, h['frame'])
                i0 = index_at(sf) if sf else None
                if i0 is None:
                    continue
                # The controller counts 2 fewer checks than the model (the grass of the walk there).
                sims = sorted(checks(i0, h['enc'], rng) - 2 for _ in range(2000))
                rows.append((os.path.basename(run.rstrip('/')), h['site'], i0, h['enc'], h['steps'],
                             st.mean(sims), sims[100], sims[1900]))
        inside = 0
        for r in rows:
            ok = r[6] <= r[4] <= r[7]
            inside += ok
            print(f'{r[0]:22s} {r[1]:11s} i0 {r[2]:4d} enc {r[3]:2d} played {r[4]:4d} model {r[5]:6.1f} '
                  f'[{r[6]}, {r[7]}]{"" if ok else "  OUT"}')
        if rows:
            print(f'{inside} of {len(rows)} inside the model 90 % band; mean played '
                  f'{st.mean(r[4] for r in rows):.1f}, model {st.mean(r[5] for r in rows):.1f}')
        return 0
    if cmd == 'expect':
        rate = 21
        if '--rate' in rest:
            i = rest.index('--rate')
            rate = int(rest[i + 1])
            rest = rest[:i] + rest[i + 2:]
        rng = random.Random(1)
        for i0 in (int(x) for x in rest):
            draws = []
            for _ in range(4000):
                n, enc = 0, 0
                while True:
                    enc += 1
                    if rng.random() < 0.35:
                        break
                n = checks(i0, enc, rng, rate)
                draws.append((n, enc))
            print(f'index {i0}: checks to a 35 % species mean {st.mean(d[0] for d in draws):.1f} '
                  f'(p90 {sorted(d[0] for d in draws)[3600]}), encounters {st.mean(d[1] for d in draws):.2f}')
        return 0
    print(__doc__)
    return 2


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
