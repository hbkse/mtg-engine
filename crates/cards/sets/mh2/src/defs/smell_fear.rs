use crate::helpers::*;
use crate::ids::SMELL_FEAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Smell Fear: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
// Target creature you control fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SMELL_FEAR, "Smell Fear", "{1}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(opponents_creature()).optional(),
        ],
        Effect::seq(vec![
            Effect::Proliferate,
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
