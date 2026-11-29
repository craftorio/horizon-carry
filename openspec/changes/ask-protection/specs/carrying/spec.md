## ADDED Requirements

### Requirement: Protection mods decide on a pick-up

A protection mod at the default listener priority SHALL hear a right click on a block or a mob before Carry. Before
Carry takes a block without contents, it SHALL ask the game's break path whether the player may break that block,
and it SHALL NOT take the block when the answer is no.

#### Scenario: A chest in a claim without trust

- **WHEN** a player without container trust sneaks with empty hands and right-clicks a chest in a claim of Grief
  Protection
- **THEN** the chest stays, and the player sees the message of the claim

#### Scenario: A block without contents in a claim

- **WHEN** a player without build trust sneaks with empty hands and right-clicks an oak log that the rules let Carry
  take, in a claim
- **THEN** the log stays, and the player sees the message of the claim

#### Scenario: Outside claims

- **WHEN** a player picks up a chest outside claims
- **THEN** Carry picks it up as before

### Requirement: Protection mods decide on a put-down

After Carry puts a block down for a player, on a click or into water, it SHALL ask the game's break path whether the
player may break the block there. When the answer is no, Carry SHALL set the block from before back, and the player
SHALL still carry the load.

#### Scenario: A put-down in a claim without build trust

- **WHEN** a carrying player without build trust right-clicks the floor of a claim, or water in it
- **THEN** no block goes down there, the floor or the water stays, and the player still carries the load

#### Scenario: A put-down with build trust

- **WHEN** a carrying player with build trust right-clicks the floor of a claim
- **THEN** the block goes down whole
