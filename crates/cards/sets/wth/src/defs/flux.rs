use crate::ids::FLUX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Flux: Each player discards any number of cards, then draws that many cards.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLUX, "Flux", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::EachPlayer,
                max: None,
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::CountEvents {
                        event: EventFilter::new(EventKind::Discarded)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    },
                }),
            },
            Effect::draw(1),
        ]),
    )
}
