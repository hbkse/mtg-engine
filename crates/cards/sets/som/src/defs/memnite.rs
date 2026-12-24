use crate::ids::MEMNITE;
use mtg_engine_core::card::{CardDefinition, CardType};

// Memnite:
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEMNITE, "Memnite", "{0}", &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
}
