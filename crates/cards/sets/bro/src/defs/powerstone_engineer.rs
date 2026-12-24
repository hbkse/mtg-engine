use crate::helpers::*;
use crate::ids::POWERSTONE_ENGINEER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Powerstone Engineer: When this creature dies, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POWERSTONE_ENGINEER,
        "Powerstone Engineer",
        "{1}{W}",
        &["Human", "Artificer"],
        2,
        1,
    )
    .with_ability(
        Ability::when_dies(create_powerstones(1))
            .with_text("When this creature dies, create a tapped Powerstone token."),
    )
}
