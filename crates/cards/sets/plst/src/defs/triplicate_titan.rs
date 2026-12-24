use crate::helpers::*;
use crate::ids::TRIPLICATE_TITAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Triplicate Titan: Flying, vigilance, trample
// When this creature dies, create a 3/3 colorless Golem artifact creature token with flying, a 3/3 colorless Golem artifact creature token with vigilance, and a 3/3 colorless Golem artifact creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRIPLICATE_TITAN,
        "Triplicate Titan",
        "{9}",
        &["Golem"],
        9,
        9,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::when_dies(
            Effect::create_together(vec![Effect::create_tokens(
                    token("c21", token_ids::GOLEM_3_3_COLORLESS_ARTIFACT_FLYING),
                    1,
                ),Effect::create_tokens(
                        token("c21", token_ids::GOLEM_3_3_COLORLESS_ARTIFACT_VIGILANCE),
                        1,
                    ),Effect::create_tokens(
                        token("c21", token_ids::GOLEM_3_3_COLORLESS_ARTIFACT_TRAMPLE),
                        1,
                    )]),
        )
        .with_text("When this creature dies, create a 3/3 colorless Golem artifact creature token with flying, a 3/3 colorless Golem artifact creature token with vigilance, and a 3/3 colorless Golem artifact creature token with trample."),
    )
}
