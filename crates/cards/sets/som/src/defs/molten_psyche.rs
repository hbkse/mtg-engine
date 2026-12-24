use crate::helpers::*;
use crate::ids::MOLTEN_PSYCHE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::*;

// Molten Psyche: Each player shuffles the cards from their hand into their library, then draws that many cards.
// Metalcraft — If you control three or more artifacts, Molten Psyche deals damage to each opponent equal to the number of cards that player has drawn this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOLTEN_PSYCHE, "Molten Psyche", "{1}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            each_player_reshuffles_their_hand(),
            Effect::when(
                metalcraft(),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ThatPlayer),
                        amount: Amount::CountEvents {
                            event: EventFilter::new(EventKind::Drew)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisTurn,
                        },
                    }),
                },
            ),
        ]),
    )
}
