use crate::ids::VANQUISH_THE_WEAK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vanquish the Weak: Destroy target creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VANQUISH_THE_WEAK, "Vanquish the Weak", "{2}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().max_power(3))],
        Effect::Destroy(Objects::Target(0)),
    )
}
