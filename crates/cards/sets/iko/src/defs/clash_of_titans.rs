use crate::ids::CLASH_OF_TITANS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Clash of Titans: Target creature fights another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLASH_OF_TITANS, "Clash of Titans", "{3}{R}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
