use crate::helpers::*;
use crate::ids::AJANIS_WELCOME;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ajani's Welcome: Whenever a creature you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AJANIS_WELCOME, "Ajani's Welcome", "{W}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a creature you control enters, you gain 1 life."),
    )
}
