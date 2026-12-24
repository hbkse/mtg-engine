use crate::ids::DISCIPLE_OF_MALICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Disciple of Malice: Protection from white
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCIPLE_OF_MALICE,
        "Disciple of Malice",
        "{1}{B}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(Ability::cycling("{2}"))
}
