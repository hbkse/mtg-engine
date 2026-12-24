use crate::ids::REAVE_SOUL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reave Soul: Destroy target creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REAVE_SOUL, "Reave Soul", "{1}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().max_power(3))],
        Effect::Destroy(Objects::Target(0)),
    )
}
