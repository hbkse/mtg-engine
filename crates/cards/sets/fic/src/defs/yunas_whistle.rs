use crate::ids::YUNAS_WHISTLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yuna's Whistle: Reveal cards from the top of your library until you reveal a creature card. Put that card into your hand and the rest on the bottom of your library in a random order. When you reveal a creature card this way, put X +1/+1 counters on target creature you control, where X is the mana value of that card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YUNAS_WHISTLE, "Yuna's Whistle", "{1}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            }
            .named("found"),
            // Rule 603.12: "when you reveal a creature card this way".
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("found"),
                    n: 1,
                },
                Effect::seq(vec![
                    Effect::SetX(Amount::Aggregate {
                        over: Objects::named("found"),
                        what: Aggregate::TotalManaValue,
                    }),
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature().you_control()],
                        effect: Box::new(Effect::PutCounters {
                            on: Objects::Target(0),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::X,
                        }),
                    },
                ]),
            ),
        ]),
    )
}
