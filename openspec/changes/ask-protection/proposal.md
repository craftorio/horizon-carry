# Carry: protection mods decide on a pick-up and a put-down

## Why

On 2026-11-29 a player without trust picked up a chest in another player's claim of Grief Protection, and put a
chest down in it. Two causes:

- Carry heard the right click before Grief Protection (the same listener priority; Carry comes first in
  installation order) and cancelled it, so the claim was never asked.
- Carry takes a block out and puts one in with `set_block`. A protection mod hears neither.

## What changes

- The pick-up hooks (`right_click_block`, `entity_interact`) run at the listener priority -1000: a protection mod
  at the default priority refuses the click first. A block with contents and a mob are used, so the rules for a use
  hold (in a claim of Grief Protection: container trust).
- Before Carry takes a block without contents, and after it puts a block down (on a click, or into water), it asks
  the game whether the player may break the block there: it breaks the block as the player
  (`PlayerRef::destroy_block`). The game's checks (spawn protection, game mode) and every mod's `break_block` run.
  Carry's own `break_block` runs last of all mods (priority `i32::MIN`): when the break comes to it, it cancels the
  break, so nothing breaks or drops, and the answer is yes. When a mod refuses the break, that mod tells the player
  why: Carry does not take the block, or it sets the old block back (air, water, grass) and the player still carries
  the load. So any protection mod decides, not only Grief Protection (in its claims: build trust).
- The place sound plays only when the block stays.
- The version 0.6.1.

## Non-goals

- A mob put down is not asked about: a mob may walk into a claim too.
- What a dying player carries goes down where they die, in a claim too: the load must not be lost.
- No new host call in Horizon (the owner's rule: avoid Horizon changes).
