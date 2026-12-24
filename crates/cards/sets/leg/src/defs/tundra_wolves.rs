use crate::ids::TUNDRA_WOLVES;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;

// Tundra Wolves: First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TUNDRA_WOLVES, "Tundra Wolves", "{W}", &["Wolf"], 1, 1)
        .with_keywords(&[FirstStrike])
}
