use crate::ids::FIRESTORM_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Firestorm Hellkite: Flying, trample
// Cumulative upkeep {U}{R} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRESTORM_HELLKITE,
        "Firestorm Hellkite",
        "{4}{U}{R}",
        &["Dragon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::cumulative_upkeep("{U}{R}"))
}
