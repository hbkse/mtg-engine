use crate::helpers::*;
use crate::ids::BROODMATE_DRAGON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Broodmate Dragon: Flying
// When this creature enters, create a 4/4 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROODMATE_DRAGON,
        "Broodmate Dragon",
        "{3}{B}{R}{G}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ala", token_ids::DRAGON_4_4_RED_FLYING),
            1,
        ))
        .with_text(
            "When this creature enters, create a 4/4 red Dragon creature token with flying.",
        ),
    )
}
