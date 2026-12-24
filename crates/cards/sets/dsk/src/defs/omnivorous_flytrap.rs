use crate::helpers::*;
use crate::ids::OMNIVOROUS_FLYTRAP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Omnivorous Flytrap: Delirium — Whenever this creature enters or attacks, if there are four or more card types among cards in your graveyard, distribute two +1/+1 counters among one or two target creatures. Then if there are six or more card types among cards in your graveyard, double the number of +1/+1 counters on those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OMNIVOROUS_FLYTRAP,
        "Omnivorous Flytrap",
        "{2}{G}",
        &["Plant"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            delirium(),
            vec![TargetSpec::creature().divided_among_at_most(2, 2)],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: card_types_in_your_graveyard(),
                        n: 6,
                    },
                    Effect::DoubleCounters {
                        on: Objects::EachTarget,
                        counter: Some(CounterKind::PlusOnePlusOne),
                    },
                ),
            ]),
        )
        .with_text("Delirium — Whenever this creature enters or attacks, if there are four or more card types among cards in your graveyard, distribute two +1/+1 counters among one or two target creatures. Then if there are six or more card types among cards in your graveyard, double the number of +1/+1 counters on those creatures."),
    )
}
