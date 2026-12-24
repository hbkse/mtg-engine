use crate::ids::VENSERS_SLIVER;
use mtg_engine_core::card::{CardDefinition, CardType};

// Venser's Sliver:
pub fn card() -> CardDefinition {
    CardDefinition::creature(VENSERS_SLIVER, "Venser's Sliver", "{5}", &["Sliver"], 3, 3)
        .also_type(CardType::Artifact)
}
