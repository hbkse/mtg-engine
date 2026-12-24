use crate::helpers::*;
use crate::ids::MUSCLE_BURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Muscle Burst: Target creature gets +X/+X until end of turn, where X is 3 plus the number of cards named Muscle Burst in all graveyards.
pub fn card() -> CardDefinition {
    let x = || Amount::Plus(Box::new(named_in_graveyards("Muscle Burst")), 3);
    CardDefinition::instant(MUSCLE_BURST, "Muscle Burst", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: x(),
            toughness: x(),
        },
    )
}
