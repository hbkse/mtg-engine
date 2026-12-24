use crate::ids::DWARVEN_TRADER;
use mtg_engine_core::card::CardDefinition;

// Dwarven Trader: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_TRADER, "Dwarven Trader", "{R}", &["Dwarf"], 1, 1)
}
