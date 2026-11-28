# Tasks

## 1. The carried block entity

- [x] 1.1 Horizon: `BlockEntityDrawContext::block_entity(state, entity)` on the branch `carried-block-entity-render`.
- [x] 1.2 `src/client/block.rs`: `CarriedBlock` draws the block entity and the block model, its front to the south;
      tests of the properties and the turn.
- [x] 1.3 `src/client/draw.rs`: `Shown::Block`, with the item when nothing is drawn.
- [x] 1.4 Checked in game with a client and a server of that branch (2026-11-29): a carried crystal chest shows its
      items, in first and in third person, and keeps them when it is put down.

## 2. Shipping

- [ ] 2.1 The Horizon change is in `craftorio/horizon` main and in the shipped game.
- [ ] 2.2 Bump the version, release, and ship the client and the server together.
