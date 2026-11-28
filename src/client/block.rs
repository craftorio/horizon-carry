//! A carried block with a block entity of a mod: drawn as the placed block looks, its model and what its block
//! entity draws (a crystal chest's items), from the data the block was picked up with.

use crate::prelude::*;
use mod_api::item::containers::ModBlockEntityFields;
use mod_api::{BlockState, SceneBlockEntity};

/// What a carried block of a mod's block entity draws: its state, its block entity's type and data, and the turn
/// that brings its front (`facing`) to the south.
#[derive(Clone)]
pub(crate) struct CarriedBlock {
    state: BlockState,
    properties: Vec<(String, String)>,
    entity: SceneBlockEntity,
    turn: f32,
}

impl CarriedBlock {
    /// The block of `state` with the block entity `data` (its saved data, without its `id`), or None for a block
    /// without a block entity or a state the game does not know.
    pub(crate) fn new(host: &dyn Host, state: &str, data: Option<&Compound>) -> Option<Self> {
        let data = data?;
        let parsed = host.block_state_id(state)?;
        // the data has no `id` (`saveWithoutMetadata`): the type is the one the block carries
        let id = Identifier::parse(&host.block_states().block_entity_type(parsed)?).ok()?;
        let fields = ModBlockEntityFields {
            nbt: data.clone(),
            ..Default::default()
        };
        Some(Self {
            state: parsed,
            properties: properties(state),
            entity: SceneBlockEntity::new(id, fields),
            turn: property(state, "facing").map_or(0.0, south_turn),
        })
    }

    /// Draws the block centred on the pose's origin, `size` blocks across, its front to +z. False, with nothing
    /// drawn, when no part draws its block entity (a vanilla block entity, or a mod's that draws nothing).
    pub(crate) fn draw(&self, draw: &mut dyn BlockEntityDrawContext, size: f32) -> bool {
        draw.push();
        draw.scale([size; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], self.turn, [0.0; 3]);
        draw.translate([-0.5; 3]);
        let drew = draw.block_entity(self.state, &self.entity);
        if drew {
            let properties: Vec<(&str, &str)> = self.properties.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
            // a block whose look is all its block entity's (a chest) has no model to draw
            let _ = draw.block(self.state.block(), &properties);
        }
        draw.pop();
        drew
    }
}

/// The properties of a state string, as `draw.block` takes them.
pub(crate) fn properties(state: &str) -> Vec<(String, String)> {
    let Some(inner) = state.split_once('[').and_then(|(_, rest)| rest.strip_suffix(']')) else {
        return Vec::new();
    };
    inner
        .split(',')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

/// The turn about +y, in degrees, that brings a front facing `facing` to the south (+z), as vanilla's
/// `Direction.toYRot`: none for a block that faces up or down.
pub(crate) fn south_turn(facing: &str) -> f32 {
    match facing {
        "west" => 90.0,
        "north" => 180.0,
        "east" => 270.0,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_gives_its_properties_in_order() {
        let got = properties("ironchest:crystal_chest[facing=north,type=single,waterlogged=false]");
        let want = [("facing", "north"), ("type", "single"), ("waterlogged", "false")];
        assert_eq!(got, want.map(|(k, v)| (k.to_owned(), v.to_owned())));
        assert!(properties("minecraft:stone").is_empty());
    }

    #[test]
    fn every_front_turns_to_the_south() {
        // a front along -x, -z, +x or +z, turned counterclockwise seen from above, points to +z
        for (facing, front) in [
            ("west", [-1.0f32, 0.0]),
            ("north", [0.0, -1.0]),
            ("east", [1.0, 0.0]),
            ("south", [0.0, 1.0]),
        ] {
            let turn = south_turn(facing).to_radians();
            let (sin, cos) = turn.sin_cos();
            let x = front[0] * cos + front[1] * sin;
            let z = -front[0] * sin + front[1] * cos;
            assert!(x.abs() < 1e-5 && (z - 1.0).abs() < 1e-5, "{facing}: {x} {z}");
        }
        assert_eq!(south_turn("up"), 0.0);
    }
}
