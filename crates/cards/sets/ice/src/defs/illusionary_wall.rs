use crate::ids::ILLUSIONARY_WALL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Illusionary Wall: Defender, flying, first strike
// Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLUSIONARY_WALL,
        "Illusionary Wall",
        "{4}{U}",
        &["Illusion", "Wall"],
        7,
        4,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying, Keyword::FirstStrike])
    .with_ability(Ability::cumulative_upkeep("{U}"))
}
