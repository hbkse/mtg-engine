use crate::ids::TRIUMPHANT_SURGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Triumphant Surge: Destroy target creature with power 4 or greater. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRIUMPHANT_SURGE, "Triumphant Surge", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}
