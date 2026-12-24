use crate::ids::DISCIPLE_OF_LAW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Disciple of Law: Protection from red
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCIPLE_OF_LAW,
        "Disciple of Law",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_ability(Ability::cycling("{2}"))
}
