use crate::ids::WINDREAPER_FALCON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Windreaper Falcon: Flying, protection from blue
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDREAPER_FALCON,
        "Windreaper Falcon",
        "{1}{R}{G}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
}
