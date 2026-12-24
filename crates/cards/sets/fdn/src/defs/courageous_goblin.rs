use crate::helpers::*;
use crate::ids::COURAGEOUS_GOBLIN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Courageous Goblin: Whenever this creature attacks while you control a creature with power 4 or greater, this creature gets +1/+0 and gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COURAGEOUS_GOBLIN,
        "Courageous Goblin",
        "{1}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        // Rule 603.2: "attacks while ..." is part of the trigger event,
        // checked only as it attacks (not again on resolution).
        Trigger::While {
            trigger: Box::new(Trigger::this_attacks()),
            condition: Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control().min_power(4)),
                    what: Aggregate::Count,
                },
                n: 1,
            },
        },
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::Matching(ObjectFilter::attached_self()), Menace),
        ]),
    ).with_text("Whenever this creature attacks while you control a creature with power 4 or greater, this creature gets +1/+0 and gains menace until end of turn. (It can't be blocked except by two or more creatures.)"))
}
