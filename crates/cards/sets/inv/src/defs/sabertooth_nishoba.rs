use crate::ids::SABERTOOTH_NISHOBA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sabertooth Nishoba: Trample, protection from blue and from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SABERTOOTH_NISHOBA,
        "Sabertooth Nishoba",
        "{4}{G}{W}",
        &["Cat", "Beast", "Warrior"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
