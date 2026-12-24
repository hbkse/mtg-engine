use crate::helpers::*;
use crate::ids::NEWS_HELICOPTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// News Helicopter: Flying
// When this creature enters, create a 1/1 green and white Human Citizen creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEWS_HELICOPTER,
        "News Helicopter",
        "{3}",
        &["Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("spm", token_ids::HUMAN_CITIZEN),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 green and white Human Citizen creature token.",
        ),
    )
}
