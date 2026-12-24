use crate::helpers::*;
use crate::ids::GAMBLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gamble: Search your library for a card, put that card into your hand, discard a card at random, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GAMBLE, "Gamble", "{R}")
        // Rule 701.23: the library is shuffled last, after the discard.
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Search {
                    filter: ObjectFilter::card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                    shuffle: false,
                },
                Effect::DiscardAtRandom {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]),
        )
}
