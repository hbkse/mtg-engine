use crate::helpers::*;
use crate::ids::GARRUKS_PACKLEADER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Garruk's Packleader: Whenever another creature you control with power 3 or greater enters, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARRUKS_PACKLEADER,
        "Garruk's Packleader",
        "{4}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().min_power(3).other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever another creature you control with power 3 or greater enters, you may draw a card."),
    )
}
