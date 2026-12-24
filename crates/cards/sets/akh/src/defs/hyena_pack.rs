use crate::ids::HYENA_PACK;
use mtg_engine_core::card::*;

// Hyena Pack:
pub fn card() -> CardDefinition {
    CardDefinition::creature(HYENA_PACK, "Hyena Pack", "{2}{R}{R}", &["Hyena"], 3, 4)
}
