use crate::ids::OXIDDA_FINISHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Oxidda Finisher: Affinity for Equipment (This spell costs {1} less to cast for each Equipment you control.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OXIDDA_FINISHER,
        "Oxidda Finisher",
        "{5}{R}{R}",
        &["Ogre", "Rebel"],
        7,
        5,
    )
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().subtype("Equipment").you_control(),
    ))
    .with_keywords(&[Keyword::Trample])
}
