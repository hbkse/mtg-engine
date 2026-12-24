use crate::helpers::*;
use crate::ids::ABZAN_BEASTMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Abzan Beastmaster: At the beginning of your upkeep, draw a card if you control the creature with the greatest toughness or tied for the greatest toughness.
pub fn card() -> CardDefinition {
    let toughest = |filter: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(filter),
        what: Aggregate::GreatestToughness,
    };
    CardDefinition::creature(ABZAN_BEASTMASTER, "Abzan Beastmaster", "{2}{G}", &["Dog", "Shaman"], 2, 1)
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(toughest(creatures_you_control())),
                        Box::new(toughest(ObjectFilter::creature())),
                    ),
                    n: 0,
                },
                Effect::draw(1),
            ),
        )
        .with_text("At the beginning of your upkeep, draw a card if you control the creature with the greatest toughness or tied for the greatest toughness."),
    )
}
