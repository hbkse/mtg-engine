use crate::helpers::*;
use crate::ids::CRESTED_HERDCALLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Crested Herdcaller: Trample
// When this creature enters, create a 3/3 green Dinosaur creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRESTED_HERDCALLER,
        "Crested Herdcaller",
        "{3}{G}{G}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("rix", token_ids::DINOSAUR_3_3_GREEN_TRAMPLE),
            1,
        ))
        .with_text(
            "When this creature enters, create a 3/3 green Dinosaur creature token with trample.",
        ),
    )
}
