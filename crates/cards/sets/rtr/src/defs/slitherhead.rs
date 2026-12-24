use crate::ids::SLITHERHEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Slitherhead: Scavenge {0}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLITHERHEAD,
        "Slitherhead",
        "{B/G}",
        &["Plant", "Zombie"],
        1,
        1,
    )
    .with_ability(Ability::scavenge("{0}"))
}
