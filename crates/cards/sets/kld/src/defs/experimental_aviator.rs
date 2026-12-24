use crate::helpers::*;
use crate::ids::EXPERIMENTAL_AVIATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Experimental Aviator: Flying
// When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPERIMENTAL_AVIATOR,
        "Experimental Aviator",
        "{3}{U}{U}",
        &["Human", "Artificer"],
        0,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("kld", token_ids::THOPTER_1_1_COLORLESS),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with flying."),
    )
}
