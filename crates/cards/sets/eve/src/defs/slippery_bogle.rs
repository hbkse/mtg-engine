use crate::ids::SLIPPERY_BOGLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Slippery Bogle: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLIPPERY_BOGLE, "Slippery Bogle", "{G/U}", &["Beast"], 1, 1)
        .with_keywords(&[Keyword::Hexproof])
}
