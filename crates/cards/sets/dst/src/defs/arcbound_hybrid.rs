use crate::ids::ARCBOUND_HYBRID;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Arcbound Hybrid: Haste
// Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCBOUND_HYBRID, "Arcbound Hybrid", "{4}", &["Beast"], 0, 0)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Haste])
        .modular(2)
}
