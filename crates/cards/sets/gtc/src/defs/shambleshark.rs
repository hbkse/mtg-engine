use crate::ids::SHAMBLESHARK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Shambleshark: Flash
// Evolve
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAMBLESHARK,
        "Shambleshark",
        "{G}{U}",
        &["Shark", "Crab"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::evolve())
}
