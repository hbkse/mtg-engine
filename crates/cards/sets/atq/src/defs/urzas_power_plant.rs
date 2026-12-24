use crate::helpers::*;
use crate::ids::URZAS_POWER_PLANT;
use mtg_engine_core::card::CardDefinition;

// Urza's Power Plant: {T}: Add {C}. If you control an Urza's Mine and an Urza's Tower, add {C}{C} instead.
pub fn card() -> CardDefinition {
    CardDefinition::land(URZAS_POWER_PLANT, "Urza's Power Plant")
        .with_subtypes(&["Urza's", "Power-Plant"])
        .with_ability(urza_land_mana(["Mine", "Tower"], 2))
}
