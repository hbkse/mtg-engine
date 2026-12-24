use crate::ids::BIOSHIFT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Bioshift: Move any number of +1/+1 counters from target creature onto another target creature with the same controller.
pub fn card() -> CardDefinition {
    let same_controller = || {
        ObjectFilter::creature()
            .controlled_by_target_or_its_controller(0)
            .other_than_target(0)
    };
    CardDefinition::instant(BIOSHIFT, "Bioshift", "{G/U}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(same_controller()).separate_word(),
        ],
        // Ruling: with different controllers as it resolves, nothing moves.
        Effect::when(
            Condition::Matches {
                what: Objects::Target(1),
                filter: same_controller(),
            },
            Effect::seq(vec![
                // Rule 608.2d: how many, chosen as it resolves.
                Effect::ChooseNumber {
                    min: 0,
                    max: Some(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    }),
                },
                Effect::MoveCounters {
                    from: Objects::Target(0),
                    to: Objects::Target(1),
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: Some(Amount::ChosenNumber),
                },
            ]),
        ),
    )
}
