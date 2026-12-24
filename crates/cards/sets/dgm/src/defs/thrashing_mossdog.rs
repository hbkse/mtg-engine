use crate::ids::THRASHING_MOSSDOG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Thrashing Mossdog: Reach (This creature can block creatures with flying.)
// Scavenge {4}{G}{G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRASHING_MOSSDOG,
        "Thrashing Mossdog",
        "{3}{G}",
        &["Plant", "Dog"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::scavenge("{4}{G}{G}"))
}
