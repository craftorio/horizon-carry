//! Asks the game whether a player may break a block, before Carry takes a block or leaves one.
//!
//! Carry writes the world itself: it takes a block out and puts it back with `set_block`. A protection mod (Grief
//! Protection, or any other) hears none of that. But every protection mod hears a player's break in `break_block`.
//! So Carry breaks the block as the player (`PlayerRef::destroy_block`): the game runs its own checks (spawn
//! protection, game mode), then every mod's `break_block`. Carry's own `break_block` runs last of all mods. When the
//! break comes to it, no mod refused it: Carry cancels it there, so nothing breaks or drops, and the answer is yes.
//! When a mod refuses it, that mod tells the player why, and Carry's `break_block` does not hear it: the answer is no.

use crate::prelude::*;

/// The block Carry asks about now, and whether its break came to Carry's `break_block`.
static ASKED: Mutex<Option<([i32; 3], bool)>> = Mutex::new(None);

fn asked() -> std::sync::MutexGuard<'static, Option<([i32; 3], bool)>> {
    ASKED.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Whether `player` may break the block at `pos`: the game and every mod allow it. Nothing is broken.
pub(crate) fn may_break(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> bool {
    let Some(player) = host.player(player) else {
        return false;
    };
    *asked() = Some((pos, false));
    let broken = player.destroy_block(host, pos, false);
    let answer = asked().take();
    // `broken` is true only when a mod after Carry undid Carry's cancel: then the block is gone, and Carry does not
    // put anything there.
    !broken && answer == Some((pos, true))
}

/// Carry's `break_block`: when this is the break that [`may_break`] asks about, it cancels it and notes that it
/// came here. True when it was that break.
pub(crate) fn answer(pos: [i32; 3], cancelled: &mut bool) -> bool {
    let mut asked = asked();
    match asked.as_mut() {
        Some((at, came)) if *at == pos => {
            *came = true;
            *cancelled = true;
            true
        }
        _ => false,
    }
}
