//! Protection (a claim of Grief Protection, spawn protection): Carry asks whether the player may break a block before
//! it takes a block without contents, and before it leaves a block it puts down.

use super::logic::{click_block, death, put_at};
use super::tests::{ME, UP, block, items, rules, world};
use crate::config::Rules;
use crate::prelude::*;

fn any_block() -> Rules {
    Rules::parse("[blocks]\nonly_with_contents = false\n").unwrap()
}

#[test]
fn a_block_without_contents_stays_where_the_player_may_not_break_it() {
    let mut w = world();
    w.blocks.insert([3, 0, 0], block("minecraft:oak_log[axis=y]", false));
    w.protected.insert([3, 0, 0]);
    assert_eq!(
        click_block(&mut w, &any_block(), ME, [3, 0, 0], UP),
        Some(InteractionResult::Fail)
    );
    assert!(w.blocks.contains_key(&[3, 0, 0]) && w.carried.is_empty());
    w.protected.clear();
    assert_eq!(
        click_block(&mut w, &any_block(), ME, [3, 0, 0], UP),
        Some(InteractionResult::Success)
    );
}

#[test]
fn a_chest_is_not_asked_about_as_a_break() {
    // a protection mod decides on the click on a block with contents (a use) before Carry hears it
    let mut w = world();
    w.protected.insert([2, 0, 0]);
    assert_eq!(
        click_block(&mut w, &rules(), ME, [2, 0, 0], UP),
        Some(InteractionResult::Success)
    );
    assert!(w.asked.is_empty());
}

#[test]
fn a_put_down_where_the_player_may_not_break_sets_the_old_block_back() {
    let mut w = world();
    click_block(&mut w, &rules(), ME, [2, 0, 0], UP);
    // on the stone at [3, -1, 0]: the spot [3, 0, 0] is protected
    w.protected.insert([3, 0, 0]);
    assert_eq!(
        click_block(&mut w, &rules(), ME, [3, -1, 0], UP),
        Some(InteractionResult::Fail)
    );
    assert_eq!(
        w.blocks.get(&[3, 0, 0]).map(|b| b.state.as_str()),
        Some("minecraft:air")
    );
    assert!(w.carried.contains_key(&ME));
    // water stays water
    w.blocks.insert([0, 0, 2], block("minecraft:water[level=0]", false));
    w.protected.insert([0, 0, 2]);
    assert!(!put_at(&mut w, ME, [0, 0, 2]));
    assert_eq!(w.blocks[&[0, 0, 2]].state, "minecraft:water[level=0]");
    // where it is not protected, it goes down whole
    assert!(put_at(&mut w, ME, [3, 0, 1]));
    assert_eq!(w.blocks[&[3, 0, 1]].data.as_ref(), Some(&items()));
    assert!(w.carried.is_empty());
}

#[test]
fn a_dead_player_s_load_goes_down_even_in_a_claim() {
    let mut w = world();
    click_block(&mut w, &rules(), ME, [2, 0, 0], UP);
    w.protected.insert([0, 0, 0]);
    assert!(death(&mut w, ME, [0, 0, 0]));
    assert_eq!(block_id(&w.blocks[&[0, 0, 0]].state), "minecraft:chest");
}
