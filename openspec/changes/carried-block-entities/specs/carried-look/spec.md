## ADDED Requirements

### Requirement: A carried block shows what its block entity draws

When a player carries a block whose block entity belongs to a mod and that mod draws it, every client SHALL draw the
load as the placed block looks: what the block entity draws from the data the block was picked up with, and the block
model. When nothing draws the block entity, the client SHALL draw the block's item, as for any other block.

#### Scenario: A carried crystal chest

- **WHEN** a player picks up a crystal chest of Iron Chests that holds items
- **THEN** the player in first person, and other players in third person, see the items in the carried chest

#### Scenario: A carried vanilla chest

- **WHEN** a player picks up a vanilla chest
- **THEN** the load is drawn as the chest item, as before
