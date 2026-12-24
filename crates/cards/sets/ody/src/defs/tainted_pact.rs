use crate::helpers::*;
use crate::ids::TAINTED_PACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tainted Pact: Exile the top card of your library. You may put that card into your hand unless it has the same name as another card exiled this way. Repeat this process until you put a card into your hand or you exile two cards with the same name, whichever comes first.
pub fn card() -> CardDefinition {
    let exiled = |what: Aggregate| Amount::Aggregate {
        over: Objects::named("exiled"),
        what,
    };
    let shared = || Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(exiled(Aggregate::Count)),
            Box::new(exiled(Aggregate::DistinctNames)),
        ),
        n: 1,
    };
    CardDefinition::instant(TAINTED_PACT, "Tainted Pact", "{1}{B}")
        // Two of the cards exiled this way share a name once there are more cards
        // than names.
        .spell(
            vec![],
            Effect::RepeatWhile {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("top")
                    .joining("exiled"),
                    Effect::when(
                        Condition::Not(Box::new(shared())),
                        may(Effect::ReturnToHand(Objects::named("top")).named("taken")),
                    ),
                ])),
                condition: Condition::All(vec![
                    Condition::Not(Box::new(shared())),
                    Condition::AmountAtLeast {
                        amount: count(ObjectFilter::card_in_library().you_own()),
                        n: 1,
                    },
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::named("taken"),
                        filter: ObjectFilter::card_in_hand(),
                    })),
                ]),
            },
        )
}
