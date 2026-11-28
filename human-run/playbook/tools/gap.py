#!/usr/bin/env python3
"""Section-by-section gap between played tier-1 runs and Main97's WR run, power-on to Misty.

usage: gap.py <run dir>... [--json]

Landmarks are read from each run's events.jsonl (run timer seconds since New Game) and from
`human-run/video-analysis/data/wr-landmarks-misty.json` (WR video seconds; run = video - offset).
For every section between two landmarks it prints the WR time, the played median (and range), and
the split of both into trainer battles (battle start to its end), other battles (wild, catches,
the old man's demo, evolutions on the WR side) and field time (walking, text, menus, items).
Our battle end is the "battle over" event (the outcome is set, before the closing text); the WR's
is the fade back to the field, so a few seconds a fight move from our field column to the WR's
battle column. Standard library only.
"""
import json
import os
import statistics as st
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
WR = os.path.join(HERE, '..', '..', 'video-analysis', 'data', 'wr-landmarks-misty.json')
FPS = 59.7275


def load(path):
    with open(path) as f:
        return [json.loads(line) for line in f if line.strip()]


def ours(d):
    """Landmark -> timer seconds, plus the battles as (start, end, trainer or None, turns)."""
    ev = load(os.path.join(d, 'events.jsonl'))
    t0 = None
    marks = {}
    battles = []
    cur = None
    cps = {}
    for e in ev:
        k, text, fr = e['kind'], e['text'], e['frame']
        if k == 'split' and text.startswith('New Game selected'):
            t0 = fr
        if t0 is None:
            continue
        t = (fr - t0) / FPS
        c = (e.get('nums') or {}).get('checkpoint')
        if c:
            cps[c] = t
        if k == 'pbstart':
            # The lab battle's first: the Oak tutorial controller logs no "sends out" line.
            cur = {'start': t, 'trainer': None if battles else 'RIVAL_OAKS_LAB'}
        elif k == 'battle' and ' sends out ' in text and cur is not None:
            cur['trainer'] = text.split(' sends out ')[0]
        elif k == 'battle' and text.startswith('battle over') and cur is not None:
            cur['end'] = t
            cur['turns'] = (e.get('nums') or {}).get('turns', 0)
            battles.append(cur)
            cur = None
    for b in battles:
        tr = b['trainer'] or ''
        if tr.startswith('RIVAL_OAKS_LAB'):
            marks.setdefault('lab_start', b['start'])
        for key, name in (('sammy_start', 'BUG_CATCHER_SAMMY'), ('liam_start', 'CAMPER_LIAM'),
                          ('brock_start', 'LEADER_BROCK'), ('colton_start', 'BUG_CATCHER_COLTON'),
                          ('misty_start', 'LEADER_MISTY')):
            if tr == name:
                marks.setdefault(key, b['start'])
        for key, name in (('brock_end', 'LEADER_BROCK'), ('james_end', 'BUG_CATCHER_JAMES'),
                          ('miguel_end', 'SUPER_NERD_MIGUEL'), ('misty_end', 'LEADER_MISTY')):
            if tr == name:
                marks[key] = b['end']
    for key, cp in (('lab_exit', 'rival-lab'), ('viridian', 'viridian'), ('oldman_done', 'tutorial'),
                    ('forest_out', 'forest-north'), ('mart_exit', 'pewter-mart'),
                    ('mtmoon_pc', 'mt-moon-pc'), ('megakick', 'mega-kick'), ('section_end', 'misty')):
        if cp in cps:
            marks[key] = cps[cp]
    marks['new_game'] = 0.0
    return marks, battles


def split(battles, a, b):
    """Seconds of trainer battles and of other battles inside [a, b)."""
    tr = other = 0.0
    turns = 0
    for x in battles:
        s, e = max(x['start'], a), min(x['end'], b)
        if e - s < 0.5:  # a battle that starts at the section's end belongs to the next one
            continue
        if x.get('trainer'):
            tr += e - s
            turns += x.get('turns', 0)
        else:
            other += e - s
    return tr, other, turns


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    wr = json.load(open(WR))
    off = wr['offset_s']
    wmarks = {k: v['video_s'] - off for k, v in wr['landmarks'].items()}
    wmarks['new_game'] = 0.0
    wb = [{'start': b['t0'] - off, 'end': b['t1'] - off, 'trainer': b.get('trainer'),
           'turns': b.get('menus', 0)} for b in wr['battles']]
    runs = [ours(d) for d in args]
    rows = []
    for name, a, b in wr['sections']:
        wa, wbnd = wmarks[a], wmarks[b]
        wt = wbnd - wa
        wtr, wot, wturns = split(wb, wa, wbnd)
        vals = []
        for marks, bs in runs:
            if a in marks and b in marks:
                tr, ot, turns = split(bs, marks[a], marks[b])
                vals.append((marks[b] - marks[a], tr, ot, turns))
        if not vals:
            continue
        med = lambda i: st.median(v[i] for v in vals)
        rows.append({
            'section': name, 'from': a, 'to': b,
            'wr': round(wt, 1), 'wr_trainer': round(wtr, 1), 'wr_other': round(wot, 1),
            'wr_field': round(wt - wtr - wot, 1), 'wr_menus': wturns,
            'ours_median': round(med(0), 1), 'ours_min': round(min(v[0] for v in vals), 1),
            'ours_max': round(max(v[0] for v in vals), 1), 'n': len(vals),
            'ours_trainer': round(med(1), 1), 'ours_other': round(med(2), 1),
            'ours_field': round(st.median(v[0] - v[1] - v[2] for v in vals), 1),
            'ours_turns': med(3),
            'wr_at_end': round(wbnd, 1),
            'ours_at_end': round(st.median(m[b] for m, _ in runs if b in m), 1),
        })
    if '--json' in sys.argv:
        print(json.dumps(rows, indent=1))
        return
    print('| section | WR | played median (min-max) | gap | WR trainer / other / field | played trainer / other / field | menus WR / played | at end WR / played |')
    print('| --- | --- | --- | --- | --- | --- | --- | --- |')
    for r in rows:
        print(f"| {r['section']} | {r['wr']:.0f} | {r['ours_median']:.0f} ({r['ours_min']:.0f}-{r['ours_max']:.0f}) | "
              f"{r['ours_median'] - r['wr']:+.0f} | {r['wr_trainer']:.0f} / {r['wr_other']:.0f} / {r['wr_field']:.0f} | "
              f"{r['ours_trainer']:.0f} / {r['ours_other']:.0f} / {r['ours_field']:.0f} | {r['wr_menus']} / {r['ours_turns']:.0f} | "
              f"{int(r['wr_at_end'] // 60)}:{r['wr_at_end'] % 60:04.1f} / {int(r['ours_at_end'] // 60)}:{r['ours_at_end'] % 60:04.1f} |")


if __name__ == '__main__':
    main()
