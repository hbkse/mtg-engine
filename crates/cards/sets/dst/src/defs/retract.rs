use crate::helpers::*;
use crate::ids::RETRACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Retract: Return all artifacts you control to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RETRACT, "Retract", "{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(artifact().you_control())),
    )
}
