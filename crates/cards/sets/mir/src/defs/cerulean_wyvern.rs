use crate::ids::CERULEAN_WYVERN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cerulean Wyvern: Flying, protection from green
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CERULEAN_WYVERN,
        "Cerulean Wyvern",
        "{4}{U}",
        &["Drake"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
    ))
}
