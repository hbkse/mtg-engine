use crate::helpers::*;
use crate::ids::OXIDIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Oxidize: Destroy target artifact. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OXIDIZE, "Oxidize", "{G}").spell(
        vec![TargetSpec::object(artifact())],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
