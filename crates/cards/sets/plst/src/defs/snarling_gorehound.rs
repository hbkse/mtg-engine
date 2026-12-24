use crate::helpers::creatures_you_control;
use crate::ids::SNARLING_GOREHOUND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Snarling Gorehound: Menace
// Whenever another creature you control with power 2 or less enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNARLING_GOREHOUND,
        "Snarling Gorehound",
        "{B}",
        &["Dog"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other().max_power(2)),
            vec![],
            Effect::surveil(1),
        )
        .with_text("Whenever another creature you control with power 2 or less enters, surveil 1."),
    )
}
