use crate::ids::ARCBOUND_BRUISER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Arcbound Bruiser: Modular 3 (This creature enters with three +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCBOUND_BRUISER,
        "Arcbound Bruiser",
        "{5}",
        &["Golem"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .modular(3)
}
