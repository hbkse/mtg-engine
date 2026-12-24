use crate::ids::BLOOD_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Blood Knight: First strike, protection from white
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_KNIGHT,
        "Blood Knight",
        "{R}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
}
