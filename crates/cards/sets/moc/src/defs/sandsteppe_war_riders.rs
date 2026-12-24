use crate::ids::SANDSTEPPE_WAR_RIDERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Sandsteppe War Riders: Trample
// At the beginning of combat on your turn, bolster X, where X is the number of differently named artifact tokens you control. (Choose a creature with the least toughness among creatures you control and put X +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDSTEPPE_WAR_RIDERS,
        "Sandsteppe War Riders",
        "{3}{G}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::bolster(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .token(true)
                        .you_control(),
                ),
                what: Aggregate::DistinctNames,
            }),
        )
        .with_text("At the beginning of combat on your turn, bolster X, where X is the number of differently named artifact tokens you control."),
    )
}
