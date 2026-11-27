# human-run journal

One file per session entry. **Every entry written before the 2026-11-27 cleanup commit describes the old
approach**: a hidden, full-knowledge policy with lookahead, scored on old `plans/` parameter blocks, most of
which have since been removed. Some of those file names carry dates later than 2026-11-27, but they are old
entries too. Their measured facts are still valid: decomp citations, emulator calibrations, video evidence.
Their plan numbers, plan rankings and tools may no longer exist.

Old entries that feed the new approach directly:

- `2026-11-27-17-00-encounter-seed.md`: the wild-encounter seed is fixed by the title press; the step gates
  depend on per-frame RNG; the 1-encounter and 2-encounter title frames.
- `2026-11-27-20-00-main97-target-frame.md`: Main97's title press is our frame 2640, and his hardware wild seed
  is 51591. That gives 1 encounter to Sammy. mGBA reads a TM1 value 62 cycles off there, so tier 1 cannot
  reproduce his seed.
- `2026-11-27-19-00-main97-frame-check.md`: how fast Main97 decides on a title press, his miss cycle, his
  press timing.

From the cleanup on, the approach is the observable-rule playbook (`../NEXT.md`).
