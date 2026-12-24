use crate::ids::WHITE_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// White Knight: First strike (This creature deals combat damage before creatures without first strike.)
// Protection from black (This creature can't be blocked, targeted, dealt damage, or enchanted by anything black.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHITE_KNIGHT,
        "White Knight",
        "{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
}
