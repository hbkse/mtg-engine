//! Afflict (rule 702.130): "Afflict N" means "Whenever this creature
//! becomes blocked, defending player loses N life." (702.130a), a
//! triggered ability built from `Trigger::BecomesBlocked` (509.3c: once
//! however many creatures block it) and `PlayerRef::DefendingPlayer` (for a
//! creature attacking a planeswalker or battle, that permanent's
//! controller or protector, 506.2 / 508.5). Rule 702.130b: each instance
//! triggers separately.

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, PlayerRef};
use crate::target::ObjectFilter;

impl Ability {
    /// Afflict N (rule 702.130a).
    pub fn afflict(n: i32) -> Ability {
        Self::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::LoseLife {
                player: PlayerRef::DefendingPlayer,
                amount: Amount::Fixed(n),
            },
        )
        .with_text(&format!("Afflict {n}"))
    }
}
