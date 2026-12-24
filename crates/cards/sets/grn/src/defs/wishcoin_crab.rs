use crate::ids::WISHCOIN_CRAB;
use mtg_engine_core::card::CardDefinition;

// Wishcoin Crab: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WISHCOIN_CRAB, "Wishcoin Crab", "{3}{U}", &["Crab"], 2, 5)
}
