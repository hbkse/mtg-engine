use crate::helpers::*;
use crate::ids::FINNEAS_ACE_ARCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Finneas, Ace Archer: Reach, vigilance
// Whenever Finneas attacks, put a +1/+1 counter on each other creature you control that's a token or a Rabbit. Then if creatures you control have total power 10 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FINNEAS_ACE_ARCHER,
        "Finneas, Ace Archer",
        "{G}{W}",
        &["Rabbit", "Archer"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Matching(creatures_you_control().other().any_of(
                    vec![
                        ObjectFilter::creature().token(true),
                        ObjectFilter::creature().subtype("Rabbit"),
                    ],
                ))),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(creatures_you_control()),
                            what: Aggregate::TotalPower,
                        },
                        n: 10,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Whenever Finneas attacks, put a +1/+1 counter on each other creature you control that's a token or a Rabbit. Then if creatures you control have total power 10 or greater, draw a card."),
    )
}
