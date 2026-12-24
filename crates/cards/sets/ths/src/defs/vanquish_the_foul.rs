use crate::ids::VANQUISH_THE_FOUL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vanquish the Foul: Destroy target creature with power 4 or greater. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VANQUISH_THE_FOUL, "Vanquish the Foul", "{5}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::scry(1)]),
    )
}
