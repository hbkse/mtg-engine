use crate::ids::REGRESS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Regress: Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REGRESS, "Regress", "{2}{U}").spell(
        vec![TargetSpec::permanent()],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
