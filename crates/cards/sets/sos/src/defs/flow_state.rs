use crate::ids::FLOW_STATE;
use mtg_engine_core::card::{CardDefinition, CardType, CardType::*};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, LibraryPosition, Objects,
    PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Flow State: Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order. If there is an instant card and a sorcery card in your graveyard, instead put two of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLOW_STATE, "Flow State", "{1}{U}").spell(vec![], {
        let take = |n: u32| {
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(3),
                    filter: ObjectFilter::card_in_library(),
                    min: n,
                    max: n,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::PutIntoLibrary {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(3 - n as i32)),
                    },
                    position: LibraryPosition::BottomInAnyOrder,
                },
            ])
        };
        let has = |t: CardType| Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::card_in_graveyard().with_type(t).you_control(),
                ),
                what: Aggregate::Count,
            },
            n: 1,
        };
        Effect::if_else(
            Condition::All(vec![has(Instant), has(Sorcery)]),
            take(2),
            take(1),
        )
    })
}
