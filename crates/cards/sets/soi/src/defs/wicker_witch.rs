use crate::ids::WICKER_WITCH;
use mtg_engine_core::card::{CardDefinition, CardType};

// Wicker Witch:
pub fn card() -> CardDefinition {
    CardDefinition::creature(WICKER_WITCH, "Wicker Witch", "{3}", &["Scarecrow"], 3, 1)
        .also_type(CardType::Artifact)
}
