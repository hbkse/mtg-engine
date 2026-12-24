use crate::helpers::*;
use crate::ids::LITTJARA_KINSEEKERS;
use mtg_engine_core::ability::{Ability, Keyword::Changeling, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};

// Littjara Kinseekers: Changeling (This card is every creature type.)
// When this creature enters, if you control three or more creatures that share a creature type, put a +1/+1 counter on this creature, then scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LITTJARA_KINSEEKERS,
        "Littjara Kinseekers",
        "{3}{U}",
        &["Shapeshifter"],
        2,
        4,
    )
    .with_keywords(&[Changeling])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestNumberSharingACreatureType,
                },
                n: 3,
            },
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::scry(1)]),
        )
        .with_text("When this creature enters, if you control three or more creatures that share a creature type, put a +1/+1 counter on this creature, then scry 1."),
    )
}
