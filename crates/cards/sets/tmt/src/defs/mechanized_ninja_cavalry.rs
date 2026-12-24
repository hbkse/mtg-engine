use crate::helpers::*;
use crate::ids::MECHANIZED_NINJA_CAVALRY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Mechanized Ninja Cavalry: When this creature enters, create a 1/1 colorless Robot artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MECHANIZED_NINJA_CAVALRY,
        "Mechanized Ninja Cavalry",
        "{1}{R/W}",
        &["Robot", "Ninja"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("tmt", token_ids::ROBOT_1_1_COLORLESS_ARTIFACT),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 colorless Robot artifact creature token.",
        ),
    )
}
