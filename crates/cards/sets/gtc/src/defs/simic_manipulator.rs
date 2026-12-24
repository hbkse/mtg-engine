use crate::ids::SIMIC_MANIPULATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Simic Manipulator: Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)
// {T}, Remove one or more +1/+1 counters from this creature: Gain control of target creature with power less than or equal to the number of +1/+1 counters removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIMIC_MANIPULATOR,
        "Simic Manipulator",
        "{1}{U}{U}",
        &["Mutant", "Wizard"],
        0,
        1,
    )
    .with_ability(Ability::evolve())
    // Rules 107.3a / 602.2b: the number removed is announced as it's
    // activated, before the target is chosen (601.2b-c), and "one or more"
    // makes it at least 1.
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::RemoveXCounters(CounterKind::PlusOnePlusOne)],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power_amount(Amount::X),
            )],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .x_at_least(1)
        .with_text("{T}, Remove one or more +1/+1 counters from this creature: Gain control of target creature with power less than or equal to the number of +1/+1 counters removed this way."),
    )
}
