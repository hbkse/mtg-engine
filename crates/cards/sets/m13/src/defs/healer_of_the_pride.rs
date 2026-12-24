use crate::helpers::*;
use crate::ids::HEALER_OF_THE_PRIDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Healer of the Pride: Whenever another creature you control enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEALER_OF_THE_PRIDE,
        "Healer of the Pride",
        "{3}{W}",
        &["Cat", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever another creature you control enters, you gain 2 life."),
    )
}
