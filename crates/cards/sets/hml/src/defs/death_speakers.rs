use crate::ids::DEATH_SPEAKERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Death Speakers: Protection from black
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATH_SPEAKERS,
        "Death Speakers",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
}
