use crate::helpers::*;
use crate::ids::KOILOS_ROC;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flash, Flying},
};
use mtg_engine_core::card::CardDefinition;

// Koilos Roc: Flash
// Flying
// When this creature enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOILOS_ROC, "Koilos Roc", "{4}{U}", &["Bird"], 3, 3)
        .with_keywords(&[Flash, Flying])
        .with_ability(
            Ability::when_enters(create_powerstones(1))
                .with_text("When this creature enters, create a tapped Powerstone token."),
        )
}
