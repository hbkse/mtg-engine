use crate::ids::YAVIMAYA_BARBARIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Yavimaya Barbarian: Protection from blue
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAVIMAYA_BARBARIAN,
        "Yavimaya Barbarian",
        "{R}{G}",
        &["Elf", "Barbarian"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
}
