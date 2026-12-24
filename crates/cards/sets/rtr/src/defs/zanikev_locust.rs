use crate::ids::ZANIKEV_LOCUST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Zanikev Locust: Flying
// Scavenge {2}{B}{B}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZANIKEV_LOCUST,
        "Zanikev Locust",
        "{5}{B}",
        &["Insect"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::scavenge("{2}{B}{B}"))
}
