use crate::helpers::*;
use crate::ids::IMPASSIONED_ORATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Impassioned Orator: Whenever another creature you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPASSIONED_ORATOR,
        "Impassioned Orator",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever another creature you control enters, you gain 1 life."),
    )
}
