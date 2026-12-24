use crate::helpers::*;
use crate::ids::ARGOTHIAN_OPPORTUNIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Argothian Opportunist: When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGOTHIAN_OPPORTUNIST,
        "Argothian Opportunist",
        "{2}{G}",
        &["Human", "Scout"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(create_powerstones(1))
            .with_text("When this creature enters, create a tapped Powerstone token."),
    )
}
