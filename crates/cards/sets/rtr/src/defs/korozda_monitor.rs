use crate::ids::KOROZDA_MONITOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Korozda Monitor: Trample
// Scavenge {5}{G}{G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOROZDA_MONITOR,
        "Korozda Monitor",
        "{2}{G}{G}",
        &["Lizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::scavenge("{5}{G}{G}"))
}
