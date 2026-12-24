use crate::helpers::*;
use crate::ids::THOUGHT_GORGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Thought Gorger: Trample
// When this creature enters, put a +1/+1 counter on it for each card in your hand. If you do, discard your hand.
// When this creature leaves the battlefield, draw a card for each +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THOUGHT_GORGER, "Thought Gorger", "{2}{B}{B}", &["Horror"], 2, 2)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(ObjectFilter::card_in_hand().you_own()),
                },
                // "If you do": only when counters were actually put on it
                // (it left first, or no card in hand, or a replacement
                // stopped them: nothing is discarded).
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::CountersPut),
                        window: Window::ThisResolution,
                    },
                    Effect::DiscardObjects(Objects::Matching(ObjectFilter::card_in_hand().you_own())),
                ),
            ]))
            .with_text("When this creature enters, put a +1/+1 counter on it for each card in your hand. If you do, discard your hand."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                },
            )
            .with_text("When this creature leaves the battlefield, draw a card for each +1/+1 counter on it."),
        )
}
