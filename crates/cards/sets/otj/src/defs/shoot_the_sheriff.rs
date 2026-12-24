use crate::helpers::*;
use crate::ids::SHOOT_THE_SHERIFF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Shoot the Sheriff: Destroy target non-outlaw creature. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws. Everyone else is fair game.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHOOT_THE_SHERIFF, "Shoot the Sheriff", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with(Predicate::Not(Box::new(outlaw()))),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
