use crate::ids::ARCBOUND_MOUSER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Arcbound Mouser: Lifelink
// Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCBOUND_MOUSER, "Arcbound Mouser", "{W}", &["Cat"], 0, 0)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Lifelink])
        .modular(1)
}
