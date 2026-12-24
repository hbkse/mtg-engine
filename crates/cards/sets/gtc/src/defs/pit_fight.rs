use crate::ids::PIT_FIGHT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pit Fight: Target creature you control fights another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PIT_FIGHT, "Pit Fight", "{1}{R/G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::creature().you_control()),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)).separate_word(),
        ],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
