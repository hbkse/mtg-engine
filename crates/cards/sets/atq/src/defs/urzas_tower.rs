use crate::helpers::*;
use crate::ids::URZAS_TOWER;
use mtg_engine_core::card::CardDefinition;

// Urza's Tower: {T}: Add {C}. If you control an Urza's Mine and an Urza's Power-Plant, add {C}{C}{C} instead.
pub fn card() -> CardDefinition {
    CardDefinition::land(URZAS_TOWER, "Urza's Tower")
        .with_subtypes(&["Urza's", "Tower"])
        .with_ability(urza_land_mana(["Mine", "Power-Plant"], 3))
}
