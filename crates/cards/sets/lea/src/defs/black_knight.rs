use crate::ids::BLACK_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color::White;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Black Knight: First strike (This creature deals combat damage before creatures without first strike.)
// Protection from white (This creature can't be blocked, targeted, dealt damage, or enchanted by anything white.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_KNIGHT,
        "Black Knight",
        "{B}{B}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(White),
    ))
}
