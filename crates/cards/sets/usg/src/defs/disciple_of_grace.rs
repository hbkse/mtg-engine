use crate::ids::DISCIPLE_OF_GRACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Disciple of Grace: Protection from black
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCIPLE_OF_GRACE,
        "Disciple of Grace",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(Ability::cycling("{2}"))
}
