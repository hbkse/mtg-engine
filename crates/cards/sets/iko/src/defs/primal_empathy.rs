use crate::helpers::*;
use crate::ids::PRIMAL_EMPATHY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Primal Empathy: At the beginning of your upkeep, draw a card if you control a creature with the greatest power among creatures on the battlefield. Otherwise, put a +1/+1 counter on a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRIMAL_EMPATHY, "Primal Empathy", "{1}{G}{U}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::if_else(
                // "The greatest power": no creature has more (ties count).
                Condition::All(vec![
                    you_control_one(creatures_you_control()),
                    Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(Amount::Aggregate {
                                over: Objects::Matching(creatures_you_control()),
                                what: Aggregate::GreatestPower,
                            }),
                            Box::new(Amount::Aggregate {
                                over: Objects::Matching(ObjectFilter::creature()),
                                what: Aggregate::GreatestPower,
                            }),
                        ),
                        n: 0,
                    },
                ]),
                Effect::draw(1),
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1).named("chosen"),
                    plus_one_counter_on(Objects::named("chosen")),
                ]),
            ),
        )
        .with_text("At the beginning of your upkeep, draw a card if you control a creature with the greatest power among creatures on the battlefield. Otherwise, put a +1/+1 counter on a creature you control."),
    )
}
