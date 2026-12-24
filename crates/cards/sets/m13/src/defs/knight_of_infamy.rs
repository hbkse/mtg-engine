use crate::ids::KNIGHT_OF_INFAMY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color::White;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Knight of Infamy: Protection from white (This creature can't be blocked, targeted, dealt damage, or enchanted by anything white.)
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_INFAMY,
        "Knight of Infamy",
        "{1}{B}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(White),
    ))
    .with_ability(Ability::exalted())
}
