use crate::ids::KAROO_MEERKAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Karoo Meerkat: Protection from blue
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAROO_MEERKAT,
        "Karoo Meerkat",
        "{1}{G}",
        &["Mongoose"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
}
