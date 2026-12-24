use crate::helpers::*;
use crate::ids::FREELANCE_MUSCLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Freelance Muscle: Whenever this creature attacks or blocks, it gets +X/+X until end of turn, where X is the greatest power and/or toughness among other creatures you control.
pub fn card() -> CardDefinition {
    let others = || Objects::Matching(creatures_you_control().other());
    let greatest = |what: Aggregate| Amount::Aggregate {
        over: others(),
        what,
    };
    // "Power and/or toughness": the larger of the two greatest values.
    let x = Amount::IfElse {
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(greatest(Aggregate::GreatestPower)),
                Box::new(greatest(Aggregate::GreatestToughness)),
            ),
            n: 0,
        }),
        then: Box::new(greatest(Aggregate::GreatestPower)),
        otherwise: Box::new(greatest(Aggregate::GreatestToughness)),
    };
    CardDefinition::creature(
        FREELANCE_MUSCLE,
        "Freelance Muscle",
        "{4}{G}",
        &["Rhino", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: x.clone(),
                toughness: x,
            },
        )
        .with_text("Whenever this creature attacks or blocks, it gets +X/+X until end of turn, where X is the greatest power and/or toughness among other creatures you control."),
    )
}
