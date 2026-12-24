use crate::ids::SILVERCOAT_LION;
use mtg_engine_core::card::CardDefinition;

// Silvercoat Lion: vanilla 2/2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVERCOAT_LION, "Silvercoat Lion", "{1}{W}", &["Cat"], 2, 2)
}
