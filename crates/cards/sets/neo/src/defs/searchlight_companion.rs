use crate::helpers::*;
use crate::ids::SEARCHLIGHT_COMPANION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Searchlight Companion: Flying
// When this creature enters, create a 1/1 colorless Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEARCHLIGHT_COMPANION,
        "Searchlight Companion",
        "{3}",
        &["Drone"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("neo", token_ids::SPIRIT_1_1_COLORLESS),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 colorless Spirit creature token."),
    )
}
