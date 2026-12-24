use crate::helpers::*;
use crate::ids::SARULI_GATEKEEPERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Saruli Gatekeepers: When this creature enters, if you control two or more Gates, you gain 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SARULI_GATEKEEPERS,
        "Saruli Gatekeepers",
        "{3}{G}",
        &["Elf", "Warrior"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().subtype("Gate"), 2),
            vec![],
            Effect::gain_life(7),
        )
        .with_text("When this creature enters, if you control two or more Gates, you gain 7 life."),
    )
}
