use crate::ids::ARCBOUND_LANCER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Arcbound Lancer: First strike
// Modular 4 (This creature enters with four +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCBOUND_LANCER, "Arcbound Lancer", "{7}", &["Beast"], 0, 0)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::FirstStrike])
        .modular(4)
}
