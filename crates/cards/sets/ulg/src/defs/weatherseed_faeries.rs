use crate::ids::WEATHERSEED_FAERIES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Weatherseed Faeries: Flying, protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEATHERSEED_FAERIES,
        "Weatherseed Faeries",
        "{2}{U}",
        &["Faerie"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
