use mtg_engine_core::card::CardDefinition;

/// A colorless artifact token named Scrap, with no abilities.
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Scrap", &[])
}
