use crate::ids::ARACHNOID;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Arachnoid: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARACHNOID, "Arachnoid", "{6}", &["Spider"], 2, 6)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Reach])
}
