use crate::ids::BRING_TO_TRIAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bring to Trial: Exile target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRING_TO_TRIAL, "Bring to Trial", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::exile(Objects::Target(0)),
    )
}
