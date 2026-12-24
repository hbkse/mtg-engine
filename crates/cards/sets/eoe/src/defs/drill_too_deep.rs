use crate::helpers::*;
use crate::ids::DRILL_TOO_DEEP;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drill Too Deep: Choose one —
// • Put five charge counters on target Spacecraft or Planet you control.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRILL_TOO_DEEP, "Drill Too Deep", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Spacecraft")
                    .subtype("Planet"),
            )],
            put_counters(Objects::Target(0), charge(), 5),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
