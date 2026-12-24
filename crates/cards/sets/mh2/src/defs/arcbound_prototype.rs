use crate::ids::ARCBOUND_PROTOTYPE;
use mtg_engine_core::card::{CardDefinition, CardType};

// Arcbound Prototype: Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCBOUND_PROTOTYPE,
        "Arcbound Prototype",
        "{1}{W}",
        &["Assembly-Worker"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .modular(2)
}
