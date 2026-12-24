use crate::helpers::*;
use crate::ids::ADVICE_FROM_THE_FAE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Advice from the Fae: ({2/U} can be paid with any two mana or with {U}. This card's mana value is 6.)
// Look at the top five cards of your library. If you control more creatures than each other player, put two of those cards into your hand. Otherwise, put one of them into your hand. Then put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    let choose = |n: u32| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(5),
        filter: ObjectFilter::card_in_library(),
        min: n,
        max: n,
        destination: CardDestination::Hand,
        rest: RestDestination::BottomOfLibraryAnyOrder,
        together: vec![],
    };
    CardDefinition::sorcery(
        ADVICE_FROM_THE_FAE,
        "Advice from the Fae",
        "{2/U}{2/U}{2/U}",
    )
    .spell(
        vec![],
        Effect::If {
            // "More creatures than each other player": no opponent controls
            // as many or more (102.2).
            condition: Condition::Not(Box::new(Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(ObjectFilter::creature().controlled_by_that_player())),
                        Box::new(count(creatures_you_control())),
                    ),
                    n: 0,
                }),
            })),
            then: Box::new(choose(2)),
            otherwise: Some(Box::new(choose(1))),
        },
    )
}
