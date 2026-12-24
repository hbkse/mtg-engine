use crate::helpers::*;
use crate::ids::WINDFALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Windfall: Each player discards their hand, then draws cards equal to the greatest number of cards a player discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINDFALL, "Windfall", "{2}{U}")
        // Rule 608.2h: every discard is done before anyone draws.
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::GreatestForPlayers {
                        players: PlayerRef::EachPlayer,
                        amount: Box::new(Amount::CountEvents {
                            event: EventFilter::new(EventKind::Discarded)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        }),
                    },
                },
            ]),
        )
}
