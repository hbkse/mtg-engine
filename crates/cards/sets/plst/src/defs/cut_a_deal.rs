use crate::ids::CUT_A_DEAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Cut a Deal: Each opponent draws a card, then you draw a card for each opponent who drew a card this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CUT_A_DEAL, "Cut a Deal", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(1),
            },
            // Each opponent who drew, however many cards (none for a draw that
            // was replaced).
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::Happened {
                        event: EventFilter::new(EventKind::Drew)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    }),
                },
            },
        ]),
    )
}
