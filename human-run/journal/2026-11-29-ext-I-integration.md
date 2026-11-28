# ext-I: B + D integration check, misty to snorlax (2026-11-29)

Merged playbook (assembled, `--check` current), release build, `--from misty --until snorlax`, no `--pb-rollback`,
seeds 83..90 resumed from `pbhunt-p7-s<seed>`, runs `ext-I-a-s83..90`, 4 at a time.

- Reached snorlax (0 rollbacks, 0 bumps): s83, s84, s88 (frames 327 368, 327 335, 334 469).
- Died in fights: S.S. Anne rival (Bulbasaur) s85, s86, s87, s89 (last checkpoint bike-voucher); Lt. Surge s90 (surge-cans).
- No stuck walk, soft-lock or controller error in any log; the Tower 6F (12, 16) lock did not occur (3 seeds got through Tower).
- The only hunt reached before snorlax is Route 5 (14 hunts, all finished). D's Route 12/15/17/21/Berry Forest hunts lie
  past snorlax and were not exercised, so nothing was disabled.
- B's own 6/8 became 3/8 on the same seeds: the Route 5 hunt shifts the RNG/party, and the S.S. Anne rival stays the main
  death (4 of 8). Deaths are not optimised here.
