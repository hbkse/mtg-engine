use crate::ids::ARCBOUND_WANDERER;
use mtg_engine_core::card::*;

// Arcbound Wanderer: Modular—Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCBOUND_WANDERER,
        "Arcbound Wanderer",
        "{6}",
        &["Golem"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .modular_sunburst()
}
