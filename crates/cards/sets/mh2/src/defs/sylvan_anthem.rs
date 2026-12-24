use crate::helpers::*;
use crate::ids::SYLVAN_ANTHEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Sylvan Anthem: Green creatures you control get +1/+1.
// Whenever a green creature you control enters, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SYLVAN_ANTHEM, "Sylvan Anthem", "{G}{G}")
        .with_ability(Ability::anthem(
            creatures_you_control().color(Color::Green),
            1,
            1,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().color(Color::Green)),
                vec![],
                Effect::scry(1),
            )
            .with_text("Whenever a green creature you control enters, scry 1."),
        )
}
