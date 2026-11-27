#!/usr/bin/env python3
"""Recover the trainer ID (TID) behind a Squirtle reading by inverting the gRngValue LCG.

Mechanism (decompiled/):
- Naming-screen exit: SeedRngAndSetTrainerId() sets gRngValue = TM1 (a u16) and gTrainerId = TM1
  (src/naming_screen.c:716-723, src/main.c:264-270, src/random.c:15-18).
- CB2_NewGame -> NewGameInitData -> InitPlayerTrainerId: TID = gTrainerId (low 16 bits),
  SID = Random() (src/oak_speech.c:1784, src/overworld.c:1527-1532, src/new_game.c:54-58,123).
  So the visible ID No. (src/trainer_card.c:820) IS the 16-bit seed of gRngValue.
- givemon -> CreateMon -> CreateBoxMon: PID low, PID high, IV word 1 (HP/Atk/Def), IV word 2
  (Spe/SpA/SpD), nature = PID % 25 (src/pokemon.c:1778,1836-1852,5020-5023).

For a reading (6 IVs, nature) this script finds every LCG state whose next four Random() calls give
those IVs and that nature, then walks backwards to find the u16 seeds (states < 65536) and the number
of advances k from the seed to the state just before the PID-low call. Output: one line per match.

Usage: tid_invert.py [--max K] < readings.jsonl   (lines with "ivs", "nature", "frame"; extra keys kept)
"""
import json
import sys

A, C, M = 1103515245, 24691, 1 << 32
AINV = pow(A, -1, M)
NATURES = ["Hardy", "Lonely", "Brave", "Adamant", "Naughty", "Bold", "Docile", "Relaxed", "Impish",
           "Lax", "Timid", "Hasty", "Serious", "Jolly", "Naive", "Modest", "Mild", "Quiet", "Bashful",
           "Rash", "Calm", "Gentle", "Sassy", "Careful", "Quirky"]


def nxt(s):
    return (A * s + C) % M


def prv(s):
    return (AINV * (s - C)) % M


def candidates(ivs, nature):
    """States s (before PID-low call) reproducing the reading."""
    w1 = ivs["HP"] | (ivs["ATK"] << 5) | (ivs["DEF"] << 10)
    w2 = ivs["SPE"] | (ivs["SPA"] << 5) | (ivs["SPD"] << 10)
    nat = NATURES.index(nature)
    out = []
    for hi in (w1, w1 | 0x8000):
        base = hi << 16
        for lo in range(65536):
            s3 = base | lo  # state after the IV-word-1 call
            s4 = nxt(s3)
            if (s4 >> 16) & 0x7FFF != w2:
                continue
            s2 = prv(s3)  # after PID high
            s1 = prv(s2)  # after PID low
            pid = ((s2 >> 16) << 16) | (s1 >> 16)
            if pid % 25 != nat:
                continue
            out.append((prv(s1), pid))
    return out


def seeds_behind(s, kmax):
    res = []
    for k in range(kmax + 1):
        if s < 65536:
            res.append((s, k))
        s = prv(s)
    return res


def main():
    kmax = 20000
    if "--max" in sys.argv:
        kmax = int(sys.argv[sys.argv.index("--max") + 1])
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        r = json.loads(line)
        hits = []
        for s, pid in candidates(r["ivs"], r["nature"]):
            for seed, k in seeds_behind(s, kmax):
                hits.append({"tid": seed, "k": k, "pid": pid})
        r["matches"] = hits
        if r.get("frame") is not None:
            r["near"] = [h for h in hits if abs(h["k"] - r["frame"]) <= 50]
        print(json.dumps(r))


if __name__ == "__main__":
    main()
