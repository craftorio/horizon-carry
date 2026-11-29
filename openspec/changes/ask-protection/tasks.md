## 1. The rules

- [x] 1.1 `src/server/probe.rs`: `may_break` (a break as the player that Carry's `break_block` answers and cancels).
- [x] 1.2 `World`: `may_break`, `set_back`, `place_sound`; `logic.rs` asks before it takes a block without contents
  and after it puts a block down, and sets the old block back on a refusal.
- [x] 1.3 `src/lib.rs`: the pick-up hooks at priority -1000, `break_block` at `i32::MIN`.
- [x] 1.4 Tests in `src/server/protect_tests.rs`.
- [x] 1.5 The version 0.6.1 in `Cargo.toml` and `horizon-mod.toml`.

## 2. Checks

- [x] 2.1 `make check`. `openspec validate --strict`.
- [x] 2.2 In game, on a local dedicated server with Grief Protection 0.3.1: untrusted players are refused (block,
  container, mob, put-down on a block and into water), trusted players and the owner are not, and nothing changes
  outside claims. Screenshots in `../horizon-work/screenshots/23-carry-claims/`.
- [ ] 2.3 Ship as a tag `v0.6.1`, together with Grief Protection 0.3.1.
