//! Battle cry (rule 702.91): a triggered ability, built from
//! `Trigger::this_attacks` and a pump of the other attacking creatures
//! (chosen as it resolves); nothing in the engine knows about it. Each
//! instance is its own triggered ability, so several instances trigger
//! separately (702.91b).

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, Objects};
use crate::target::ObjectFilter;

impl Ability {
    /// Battle cry (rule 702.91a): "Whenever this creature attacks, each
    /// other attacking creature gets +1/+0 until end of turn."
    pub fn battle_cry() -> Ability {
        Self::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().attacking().other()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text(
            "Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)",
        )
    }
}
