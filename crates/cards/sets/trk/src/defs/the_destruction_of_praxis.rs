use crate::helpers::*;
use crate::ids::THE_DESTRUCTION_OF_PRAXIS;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Destruction of Praxis: Strange new worlds — All creatures get -X/-X until end of turn, where X is the number of differently named lands you control. If X is 6 or more, create two 2/1 red Klingon Warrior creature tokens with haste.
pub fn card() -> CardDefinition {
    let x = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::DistinctNames,
    };
    CardDefinition::sorcery(
        THE_DESTRUCTION_OF_PRAXIS,
        "The Destruction of Praxis",
        "{3}{B}{B}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Scaled(Box::new(x()), -1),
                toughness: Amount::Scaled(Box::new(x()), -1),
            },
            Effect::when(
                Condition::AmountAtLeast { amount: x(), n: 6 },
                Effect::create_tokens(token("trk", token_ids::KLINGON_WARRIOR), 2),
            ),
        ]),
    )
}
