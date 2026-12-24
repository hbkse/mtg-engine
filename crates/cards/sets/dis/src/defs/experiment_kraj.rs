use crate::helpers::*;
use crate::ids::EXPERIMENT_KRAJ;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Experiment Kraj: Experiment Kraj has all activated abilities of each other creature with a +1/+1 counter on it.
// {T}: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPERIMENT_KRAJ,
        "Experiment Kraj",
        "{2}{G}{G}{U}{U}",
        &["Ooze", "Mutant"],
        4,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        ObjectFilter::creature()
            .other()
            .with_counter(CounterKind::PlusOnePlusOne),
        false,
    )))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("{T}: Put a +1/+1 counter on target creature."),
    )
}
