use crate::helpers::*;
use crate::ids::VEXILUS_PRAETOR;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flash, Vigilance},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Vexilus Praetor: Flash
// Vigilance
// Aegis of the Emperor — Commanders you control have protection from everything.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEXILUS_PRAETOR,
        "Vexilus Praetor",
        "{3}{W}",
        &["Custodes", "Warrior"],
        3,
        4,
    )
    .with_keywords(&[Flash, Vigilance])
    // Rule 903.3: outside a Commander game no permanent is a commander.
    .with_ability(have(
        ObjectFilter::permanent().commander().you_control(),
        Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any)),
    ))
}
