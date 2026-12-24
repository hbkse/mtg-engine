use crate::ids::CHANGE_OF_FORTUNE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Change of Fortune: Discard your hand, then draw a card for each card you've discarded this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHANGE_OF_FORTUNE, "Change of Fortune", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::CountEvents {
                    event: EventFilter::discarded(Who::You),
                    window: Window::ThisTurn,
                },
            },
        ]),
    )
}
