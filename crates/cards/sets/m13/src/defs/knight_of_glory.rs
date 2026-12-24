use crate::ids::KNIGHT_OF_GLORY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Knight of Glory: Protection from black (This creature can't be blocked, targeted, dealt damage, or enchanted by anything black.)
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_GLORY,
        "Knight of Glory",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(Ability::exalted())
}
