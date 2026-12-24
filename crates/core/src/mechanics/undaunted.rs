//! Undaunted (rule 702.125): a static ability of a spell that reduces its
//! cost, built by `Ability::undaunted` from `Ability::CostsLessBy`; nothing
//! in the engine knows about it.
//!
//! - 702.125a: "Undaunted" means "This spell costs {1} less to cast for each
//!   opponent you have" (118.7a: a reduction of its generic mana).
//! - 702.125b: a player who has left the game isn't counted.
//! - 702.125c: each instance applies (each is its own ability).

use crate::ability::Ability;
use crate::effect::{Amount, Condition, PlayerRef};

impl Ability {
    /// Undaunted (rule 702.125a).
    pub fn undaunted() -> Ability {
        Ability::CostsLessBy(Amount::opponents())
    }
}

impl Amount {
    /// "The number of opponents you have" (rule 102.2), those still in the
    /// game (702.125b, 800.4a).
    pub fn opponents() -> Amount {
        Amount::CountPlayers {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::All(vec![])),
        }
    }
}
