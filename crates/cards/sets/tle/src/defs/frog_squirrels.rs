use crate::helpers::*;
use crate::ids::FROG_SQUIRRELS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Frog-Squirrels: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROG_SQUIRRELS,
        "Frog-Squirrels",
        "{1}{G}",
        &["Frog", "Squirrel"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Reach])
}
