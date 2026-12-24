use crate::ids::MIDNIGHT_DUELIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Midnight Duelist: Protection from Vampires
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIDNIGHT_DUELIST,
        "Midnight Duelist",
        "{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Vampire"),
    ))
}
