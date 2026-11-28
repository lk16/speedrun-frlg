#!/usr/bin/env python3
"""Generate `sections/<id>.enc.json` (workstream D, EXTEND.md): the catch / fight / run tables of every
post-Misty section, and the hunts that top the Pokedex up to 60 before the Elite Four.

usage: enc_gen.py [--check]

The tables come from the game data, not from memory: `human-run/data/dex.json` is a dump of
`decompiled/src/data/wild_encounters.json` (the LeafGreen labels, `sites_lg`) and of the species'
catch rates (`decompiled/src/data/pokemon/species_info.h`). The slot weights are the game's own
(`decompiled/src/wild_encounter.c:70-100`, `ENCOUNTER_CHANCE_*` in `include/wild_encounter.h`): land
20 10 10 10 10 10 5 5 4 4 1 1 %. Standard library only.

Each section's rules, in this order: the statics, then one rule group per species of its sites sorted by
the species' encounter share (a catch rule applies only while the species is not owned, so an owned one
falls through to the final `*` run), then `*`: run.
"""
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent  # human-run/playbook
DEX = json.load(open(HERE.parent / "data" / "dex.json"))

LAND = [20, 10, 10, 10, 10, 10, 5, 5, 4, 4, 1, 1]
WATER = [60, 30, 5, 4, 1]


def short(m):
    return m.replace("MAP_", "").replace("_", " ").title().replace("Pokemon", "Pokémon")


def sp_name(s):
    return s.replace("SPECIES_", "").replace("_", "-").title()


def shares(site):
    """species -> (% of this site's land encounters, min level, max level)."""
    out = {}
    for i, (lo, hi, sp) in enumerate(DEX["sites_lg"][site]["land_mons"]["slots"]):
        p, a, b = out.get(sp, (0, 99, 0))
        out[sp] = (p + LAND[i], min(a, lo), max(b, hi))
    return out


def ball_rules(sp, rate, nballs):
    """Great Ball, then Poke Ball (Ultra first for a catch rate below 100: the bag has them from Fuchsia)."""
    balls = []
    if rate < 100:
        balls.append("ITEM_ULTRA_BALL")
    balls += ["ITEM_GREAT_BALL", "ITEM_POKE_BALL"]
    out = []
    for b in balls:
        # A Poke Ball multiplies the odds by 1, a Great Ball by 1.5 (`Cmd_handleballthrow`,
        # decompiled/src/battle_script_commands.c:9549-9556): 1.5x the throws for the same chance
        # (ext-M: the post-HoF dex fill buys Poke Balls, 200 yen against 600).
        n = min(8, -(-3 * nballs // 2)) if b == "ITEM_POKE_BALL" else nballs
        out.append(
            {
                "species": sp,
                "when": {"have_ge": {"item": b, "n": 1}},
                "act": {"catch": {"ball": b, "max_balls": n}},
            }
        )
    return out


def max_balls(rate):
    return 2 if rate >= 200 else 3 if rate >= 100 else 4 if rate >= 45 else 5


# ---------------------------------------------------------------------------------------------
# The sections: sites (the maps the stages walk), hunts, statics, notes.

SEC = {}


def sec(id_, sites, hunts=(), statics=(), notes=(), skip=(), only=None, full_run=True, catch=True):
    SEC[id_] = dict(sites=sites, hunts=list(hunts), statics=list(statics), notes=list(notes), skip=set(skip), only=only, full_run=full_run, catch=catch)


def hunt(after, site, species, max_s, note, ball_n=3):
    return dict(after=after, site=site, species=species, max_s=max_s, note=note, ball_n=ball_n)


exec(open(HERE / "tools" / "enc_cfg.py").read())


def build(id_, c):
    sites = c["sites"]
    agg = {}  # species -> {site: (pct, lo, hi)}
    for m in sites:
        for sp, v in shares(m).items():
            agg.setdefault(sp, {})[m] = v
    for h in c["hunts"]:
        for sp in h["species"]:
            if sp not in agg:
                for m, v in shares(h["site"]).items():
                    if m == sp:
                        pass
                agg.setdefault(sp, {})[h["site"]] = shares(h["site"]).get(sp, (0, 0, 0))
    rules = []
    for st in c["statics"]:
        rules += st
    order = sorted(agg, key=lambda sp: -sum(p for p, _, _ in agg[sp].values()))
    for sp in order:
        if sp in c["skip"] or not c["catch"]:
            continue
        info = DEX["species"][sp]
        if info.get("dex", 0) == 0:
            continue
        rate = info["catch"]
        where = ", ".join(f"{short(m)} {p} %" for m, (p, lo, hi) in sorted(agg[sp].items(), key=lambda t: -t[1][0]) if p)
        lv = [(lo, hi) for _, (p, lo, hi) in agg[sp].items()]
        lo = min(a for a, b in lv)
        hi = max(b for a, b in lv)
        rs = ball_rules(sp, rate, max_balls(rate))
        rs[0]["note"] = f"{sp_name(sp)} L{lo}-{hi}, catch rate {rate} ({where}): catch if not owned"
        rules += rs
    if c["full_run"]:
        rules.append({"species": "*", "act": "run", "note": "everything else: run"})
    out = {"sites": sites, "encounters": rules}
    hs = []
    for h in c["hunts"]:
        e = {"after": h["after"], "site": h["site"], "species": h["species"], "max_s": h["max_s"], "note": h["note"]}
        if h.get("when"):
            e["when"] = h["when"]
        hs.append(e)
    if hs:
        out["hunts"] = hs
    if c["notes"]:
        out["notes"] = c["notes"]
    return out


def main():
    check = "--check" in sys.argv
    bad = 0
    for id_, c in SEC.items():
        text = json.dumps(build(id_, c), indent=1, ensure_ascii=False) + "\n"
        p = HERE / "sections" / f"{id_}.enc.json"
        if check:
            if not p.exists() or p.read_text() != text:
                print("stale:", p)
                bad = 1
        else:
            p.write_text(text)
    sys.exit(bad)


main()
