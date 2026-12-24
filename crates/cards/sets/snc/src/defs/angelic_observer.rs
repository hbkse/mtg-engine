use crate::ids::ANGELIC_OBSERVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Angelic Observer: Affinity for Citizens (This spell costs {1} less to cast for each Citizen you control.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELIC_OBSERVER,
        "Angelic Observer",
        "{5}{W}",
        &["Angel", "Advisor"],
        3,
        3,
    )
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().subtype("Citizen").you_control(),
    ))
    .with_keywords(&[Keyword::Flying])
}
