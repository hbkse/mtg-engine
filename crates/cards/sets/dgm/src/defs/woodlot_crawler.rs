use crate::ids::WOODLOT_CRAWLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Woodlot Crawler: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
// Protection from green
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLOT_CRAWLER,
        "Woodlot Crawler",
        "{U}{B}",
        &["Insect"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Forestwalk])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
    ))
}
