use crate::ids::ARCBOUND_WORKER;
use mtg_engine_core::card::*;

// Arcbound Worker: Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCBOUND_WORKER,
        "Arcbound Worker",
        "{1}",
        &["Construct"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .modular(1)
}
