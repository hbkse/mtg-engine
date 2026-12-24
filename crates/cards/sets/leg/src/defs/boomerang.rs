use crate::ids::BOOMERANG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Boomerang: Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOOMERANG, "Boomerang", "{U}{U}").spell(
        vec![TargetSpec::permanent()],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
