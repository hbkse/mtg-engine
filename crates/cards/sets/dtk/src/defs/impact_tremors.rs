use crate::helpers::*;
use crate::ids::IMPACT_TREMORS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Impact Tremors: Whenever a creature you control enters, this enchantment deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IMPACT_TREMORS, "Impact Tremors", "{1}{R}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![],
            each_opponent_damage(1),
        ).with_text("Whenever a creature you control enters, this enchantment deals 1 damage to each opponent.")
    )
}
