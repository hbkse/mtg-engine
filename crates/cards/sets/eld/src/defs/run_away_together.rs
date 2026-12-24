use crate::ids::RUN_AWAY_TOGETHER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Run Away Together: Choose two target creatures controlled by different players. Return those creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUN_AWAY_TOGETHER, "Run Away Together", "{1}{U}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().different_controller_from(0),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(1)),
        ]),
    )
}
