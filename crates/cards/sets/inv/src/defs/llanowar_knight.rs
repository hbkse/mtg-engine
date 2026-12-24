use crate::ids::LLANOWAR_KNIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Llanowar Knight: Protection from black
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_KNIGHT,
        "Llanowar Knight",
        "{G}{W}",
        &["Elf", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
}
