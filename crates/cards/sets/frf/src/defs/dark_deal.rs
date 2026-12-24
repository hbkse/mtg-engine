use crate::ids::DARK_DEAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Dark Deal: Each player discards all the cards in their hand, then draws that many cards minus one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DARK_DEAL, "Dark Deal", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: None,
            },
            // Rule 608.2h: each player's own discards this way.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::Plus(
                        Box::new(Amount::CountEvents {
                            event: EventFilter::new(EventKind::Discarded)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        }),
                        -1,
                    ),
                }),
            },
        ]),
    )
}
