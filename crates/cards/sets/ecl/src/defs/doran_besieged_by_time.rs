use crate::helpers::creatures_you_control;
use crate::ids::DORAN_BESIEGED_BY_TIME;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Doran, Besieged by Time: Each creature spell you cast with toughness greater than its power costs {1} less to cast.
// Whenever a creature you control attacks or blocks, it gets +X/+X until end of turn, where X is the difference between its power and toughness.
pub fn card() -> CardDefinition {
    let of_it = |what: Quantity| {
        Box::new(Amount::Quantity {
            of: Objects::Triggering,
            what,
        })
    };
    // The difference between its power and toughness, whichever is greater.
    let difference = Amount::IfElse {
        condition: Box::new(Condition::Matches {
            what: Objects::Triggering,
            filter: ObjectFilter::creature().toughness_above_power(),
        }),
        then: Box::new(Amount::Minus(
            of_it(Quantity::Toughness),
            of_it(Quantity::Power),
        )),
        otherwise: Box::new(Amount::Minus(
            of_it(Quantity::Power),
            of_it(Quantity::Toughness),
        )),
    };
    CardDefinition::creature(
        DORAN_BESIEGED_BY_TIME,
        "Doran, Besieged by Time",
        "{1}{W}{B}{G}",
        &["Treefolk", "Druid"],
        0,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .with_type(CardType::Creature)
            .toughness_above_power(),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::attacks(creatures_you_control()),
                Trigger::Blocks {
                    what: creatures_you_control(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: difference.clone(),
                toughness: difference,
            },
        )
        .with_text("Whenever a creature you control attacks or blocks, it gets +X/+X until end of turn, where X is the difference between its power and toughness."),
    )
}
