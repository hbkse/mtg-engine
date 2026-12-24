//! Shadow (rule 702.28): `Keyword::Shadow`, an evasion ability (702.28a)
//! checked as blockers are declared (509.1b, `engine::combat::check_block`
//! through `shadow_forbids_block`).
//!
//! - 702.28b: a creature with shadow can't be blocked by creatures without
//!   shadow, and a creature without shadow can't be blocked by creatures
//!   with shadow. Shadow and flying are independent: a flier with shadow
//!   needs a blocker with shadow that can also block fliers.
//! - 702.28c: multiple instances are redundant (`has_keyword` is yes/no).
//! - "Can block creatures with shadow as though they didn't have shadow"
//!   (`Restriction::BlockAsThoughAttackersLacked(Evasion::Shadow)`) lifts
//!   only the first half: the blocker may block an attacker with shadow,
//!   and a blocker with shadow still can't block one without it.

use crate::ability::{Evasion, Keyword, Restriction};
use crate::ids::ObjectId;
use crate::state::GameState;

/// Rule 702.28b: whether shadow forbids `blocker` to block `attacker`.
pub(crate) fn shadow_forbids_block(s: &GameState, blocker: ObjectId, attacker: ObjectId) -> bool {
    let attacker_has = s.has_keyword(attacker, Keyword::Shadow);
    let blocker_has = s.has_keyword(blocker, Keyword::Shadow);
    if attacker_has && !blocker_has {
        return !s.restricted(blocker, |r| {
            matches!(
                r,
                Restriction::BlockAsThoughAttackersLacked(Evasion::Shadow)
            )
        });
    }
    blocker_has && !attacker_has
}
