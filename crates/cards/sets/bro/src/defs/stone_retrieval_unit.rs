use crate::helpers::*;
use crate::ids::STONE_RETRIEVAL_UNIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Stone Retrieval Unit: When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONE_RETRIEVAL_UNIT,
        "Stone Retrieval Unit",
        "{4}",
        &["Construct"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(create_powerstones(1))
            .with_text("When this creature enters, create a tapped Powerstone token."),
    )
}
