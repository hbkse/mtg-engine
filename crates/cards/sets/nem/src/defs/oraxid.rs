use crate::ids::ORAXID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Oraxid: Protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORAXID, "Oraxid", "{3}{U}", &["Crab", "Beast"], 2, 3).with_ability(
        Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red)),
    )
}
