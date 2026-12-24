use crate::ids::HAZERIDER_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hazerider Drake: Flying, protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAZERIDER_DRAKE,
        "Hazerider Drake",
        "{2}{W}{U}",
        &["Drake"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
