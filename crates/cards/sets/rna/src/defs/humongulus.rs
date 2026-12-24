use crate::ids::HUMONGULUS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Humongulus: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUMONGULUS, "Humongulus", "{4}{U}", &["Homunculus"], 2, 5)
        .with_keywords(&[Keyword::Hexproof])
}
