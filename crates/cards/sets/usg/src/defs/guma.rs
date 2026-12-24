use crate::ids::GUMA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Guma: Protection from blue
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUMA, "Guma", "{2}{R}", &["Cat"], 2, 2).with_ability(
        Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue)),
    )
}
