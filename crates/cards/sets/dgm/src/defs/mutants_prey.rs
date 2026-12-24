use crate::helpers::*;
use crate::ids::MUTANTS_PREY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mutant's Prey: Target creature you control with a +1/+1 counter on it fights target creature an opponent controls. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MUTANTS_PREY, "Mutant's Prey", "{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne)),
            TargetSpec::object(ObjectFilter::creature().opponent_controls()).separate_word(),
        ],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
