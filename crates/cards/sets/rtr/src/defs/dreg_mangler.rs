use crate::ids::DREG_MANGLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Dreg Mangler: Haste
// Scavenge {3}{B}{G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREG_MANGLER,
        "Dreg Mangler",
        "{1}{B}{G}",
        &["Plant", "Zombie"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::scavenge("{3}{B}{G}"))
}
