use crate::ids::ABBEY_GARGOYLES;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Abbey Gargoyles: Flying, protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABBEY_GARGOYLES,
        "Abbey Gargoyles",
        "{2}{W}{W}{W}",
        &["Gargoyle"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
