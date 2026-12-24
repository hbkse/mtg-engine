use crate::ids::TERRUS_WURM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Terrus Wurm: Scavenge {6}{B}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRUS_WURM,
        "Terrus Wurm",
        "{6}{B}",
        &["Zombie", "Wurm"],
        5,
        5,
    )
    .with_ability(Ability::scavenge("{6}{B}"))
}
