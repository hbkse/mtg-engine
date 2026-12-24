use crate::ids::SKYWHALERS_SHOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skywhaler's Shot: Destroy target creature with power 3 or greater. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SKYWHALERS_SHOT, "Skywhaler's Shot", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(3))],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::scry(1)]),
    )
}
