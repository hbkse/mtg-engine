use crate::helpers::*;
use crate::ids::CHURNING_EDDY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Churning Eddy: Return target creature and target land to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHURNING_EDDY, "Churning Eddy", "{3}{U}").spell(
        vec![TargetSpec::creature(), target_land().separate_word()],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
