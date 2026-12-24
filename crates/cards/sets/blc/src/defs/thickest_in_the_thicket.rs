use crate::helpers::*;
use crate::ids::THICKEST_IN_THE_THICKET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thickest in the Thicket: When this enchantment enters, put X +1/+1 counters on target creature, where X is that creature's power.
// At the beginning of your end step, draw two cards if you control the creature with the greatest power or tied for the greatest power.
pub fn card() -> CardDefinition {
    let power = |filter: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(filter),
        what: Aggregate::GreatestPower,
    };
    CardDefinition::enchantment(
        THICKEST_IN_THE_THICKET,
        "Thickest in the Thicket",
        "{3}{G}{G}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this enchantment enters, put X +1/+1 counters on target creature, where X is that creature's power."),
    )
    .with_ability(
        // The "if" comes after the instruction, so it's checked only as the
        // ability resolves (ruling), not as it triggers (603.4).
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::when(
                Condition::All(vec![
                    control_at_least(creatures_you_control(), 1),
                    Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(power(creatures_you_control())),
                            Box::new(power(ObjectFilter::creature())),
                        ),
                        n: 0,
                    },
                ]),
                Effect::draw(2),
            ),
        )
        .with_text("At the beginning of your end step, draw two cards if you control the creature with the greatest power or tied for the greatest power."),
    )
}
