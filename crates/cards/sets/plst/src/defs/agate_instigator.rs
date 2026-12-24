use crate::helpers::*;
use crate::ids::AGATE_INSTIGATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Agate Instigator: Offspring {1}{R} (You may pay an additional {1}{R} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// Whenever another creature you control enters, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGATE_INSTIGATOR,
        "Agate Instigator",
        "{1}{R}",
        &["Lizard", "Rogue"],
        1,
        3,
    )
    .offspring("{1}{R}")
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Whenever another creature you control enters, this creature deals 1 damage to each opponent."),
    )
}
