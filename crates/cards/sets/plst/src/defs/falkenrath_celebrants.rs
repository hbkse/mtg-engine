use crate::helpers::*;
use crate::ids::FALKENRATH_CELEBRANTS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Falkenrath Celebrants: Menace
// When this creature enters, create two Blood tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALKENRATH_CELEBRANTS,
        "Falkenrath Celebrants",
        "{4}{R}",
        &["Vampire"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("vow", token_ids::BLOOD), 2))
            .with_text("When this creature enters, create two Blood tokens."),
    )
}
