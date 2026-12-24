use crate::helpers::*;
use crate::ids::WARLEADERS_CALL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Warleader's Call: Creatures you control get +1/+1.
// Whenever a creature you control enters, this enchantment deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WARLEADERS_CALL, "Warleader's Call", "{1}{R}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                each_opponent_damage(1),
            )
            .with_text("Whenever a creature you control enters, this enchantment deals 1 damage to each opponent."),
        )
}
