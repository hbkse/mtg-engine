use crate::helpers::*;
use crate::ids::URZAS_MINE;
use mtg_engine_core::card::CardDefinition;

// Urza's Mine: {T}: Add {C}. If you control an Urza's Power-Plant and an Urza's Tower, add {C}{C} instead.
pub fn card() -> CardDefinition {
    CardDefinition::land(URZAS_MINE, "Urza's Mine")
        .with_subtypes(&["Urza's", "Mine"])
        .with_ability(urza_land_mana(["Power-Plant", "Tower"], 2))
}
