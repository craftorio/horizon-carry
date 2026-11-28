# Carry: a carried block shows what its block entity draws

## Why

The owner carried a filled crystal chest of Iron Chests on the dev server (2026-11-29). The items stayed in it, but
the carried chest looked empty. Carry draws a carried block as its item. A crystal chest shows its items through its
block entity (`block_entity_submit`), and an item does not have that drawing.

A mod could not draw a block entity away from its block. So the change needs a small mod API in Horizon:
`BlockEntityDrawContext::block_entity(state, entity)` (the branch `carried-block-entity-render` of
`craftorio/horizon`). Every mod can use it. The same change makes `block_states().block_entity_type(state)` answer
the type of a mod's block: it answered None, so Carry could not tell which type to draw (the saved data has no
`id`). The owner accepted the Horizon change (2026-11-29).

## What changes

- A carried block with a block entity of a mod is drawn as the placed block looks: its block entity's drawing (made
  from the data the block was picked up with) and its block model, centred where the item was, with its front
  (`facing`) to the south of the load.
- When no part draws the block entity (a vanilla block entity, or a mod's that draws nothing), the block is drawn as
  its item, as before.

## Non-goals

- Vanilla block entities (a vanilla chest, a furnace). They keep their items: the API draws only mods' block
  entities.

## Before shipping

- The Horizon change must be in the game that the server and the players run. Carry's wasm module imports the new
  call, so an older game refuses it.
