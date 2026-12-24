use crate::helpers::*;
use crate::ids::TRIUMPH_OF_FEROCITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Triumph of Ferocity: At the beginning of your upkeep, draw a card if you control the creature with the greatest power or tied for the greatest power.
pub fn card() -> CardDefinition {
    let power = |filter: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(filter),
        what: Aggregate::GreatestPower,
    };
    CardDefinition::enchantment(TRIUMPH_OF_FEROCITY, "Triumph of Ferocity", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::when(
                Condition::All(vec![
                    control_at_least(ObjectFilter::creature().you_control(), 1),
                    Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(power(creatures_you_control())),
                            Box::new(power(ObjectFilter::creature())),
                        ),
                        n: 0,
                    },
                ]),
                Effect::draw(1),
            ),
        )
        .with_text("At the beginning of your upkeep, draw a card if you control the creature with the greatest power or tied for the greatest power."),
    )
}
