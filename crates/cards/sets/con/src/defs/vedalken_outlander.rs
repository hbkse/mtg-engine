use crate::ids::VEDALKEN_OUTLANDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Vedalken Outlander: Protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_OUTLANDER,
        "Vedalken Outlander",
        "{W}{U}",
        &["Vedalken", "Scout"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
