use crate::helpers::*;
use crate::ids::DEFEND_THE_CAMPUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Defend the Campus: Choose one —
// • Creatures you control get +1/+1 until end of turn.
// • Destroy target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFEND_THE_CAMPUS, "Defend the Campus", "{3}{W}").modal(vec![
        (
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
