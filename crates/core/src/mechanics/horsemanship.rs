//! Horsemanship (rule 702.31): `Keyword::Horsemanship`, an evasion ability
//! (702.31a) checked as blockers are declared (509.1b,
//! `engine::combat::check_block` through `horsemanship_forbids_block`).
//!
//! - 702.31b: a creature with horsemanship can't be blocked by creatures
//!   without horsemanship. A creature with horsemanship can block a creature
//!   with or without it. It's independent of flying and of reach.
//! - 702.31c: multiple instances are redundant (`has_keyword` is yes/no).

use crate::ability::Keyword;
use crate::ids::ObjectId;
use crate::state::GameState;

/// Rule 702.31b: whether horsemanship forbids `blocker` to block `attacker`.
pub(crate) fn horsemanship_forbids_block(
    s: &GameState,
    blocker: ObjectId,
    attacker: ObjectId,
) -> bool {
    s.has_keyword(attacker, Keyword::Horsemanship) && !s.has_keyword(blocker, Keyword::Horsemanship)
}
