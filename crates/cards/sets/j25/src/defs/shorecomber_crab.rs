use crate::ids::SHORECOMBER_CRAB;
use mtg_engine_core::card::CardDefinition;

// Shorecomber Crab: a creature with no abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHORECOMBER_CRAB, "Shorecomber Crab", "{U}", &["Crab"], 0, 4)
}
