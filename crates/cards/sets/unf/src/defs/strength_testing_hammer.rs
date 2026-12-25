use crate::helpers::*;
use crate::ids::STRENGTH_TESTING_HAMMER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Strength-Testing Hammer: Whenever equipped creature attacks, roll a six-sided die. That creature gets +X/+0 until end of turn, where X is the result. Then if it has the greatest power or is tied for greatest power among creatures on the battlefield, draw a card.
// Equip {3}
pub fn card() -> CardDefinition {
    let greatest = Condition::All(vec![
        Condition::Matches {
            what: Objects::Triggering,
            filter: ObjectFilter::creature(),
        },
        Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                }),
                Box::new(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature()),
                    what: Aggregate::GreatestPower,
                }),
            ),
            n: 0,
        },
    ]);
    CardDefinition::equipment(STRENGTH_TESTING_HAMMER, "Strength-Testing Hammer", "{1}", "{3}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::roll_die(6, vec![]).named("result"),
                Effect::Pump {
                    what: Objects::Triggering,
                    power: Amount::named("result"),
                    toughness: Amount::Fixed(0),
                },
                Effect::when(greatest, Effect::draw(1)),
            ]),
        )
        .with_text("Whenever equipped creature attacks, roll a six-sided die. That creature gets +X/+0 until end of turn, where X is the result. Then if it has the greatest power or is tied for greatest power among creatures on the battlefield, draw a card."),
    )
}
