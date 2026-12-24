use crate::helpers::*;
use crate::ids::ECHOING_RUIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Echoing Ruin: Destroy target artifact and all other artifacts with the same name as that artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ECHOING_RUIN, "Echoing Ruin", "{1}{R}").spell(
        vec![TargetSpec::object(artifact())],
        Effect::Destroy(target_and_namesakes(artifact())),
    )
}
