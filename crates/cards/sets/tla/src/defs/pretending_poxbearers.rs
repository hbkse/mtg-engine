use crate::helpers::*;
use crate::ids::PRETENDING_POXBEARERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Pretending Poxbearers: When this creature dies, create a 1/1 white Ally creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRETENDING_POXBEARERS,
        "Pretending Poxbearers",
        "{1}{W/B}",
        &["Human", "Citizen", "Ally"],
        2,
        1,
    )
    .with_ability(
        Ability::when_dies(create_ally(1))
            .with_text("When this creature dies, create a 1/1 white Ally creature token."),
    )
}
