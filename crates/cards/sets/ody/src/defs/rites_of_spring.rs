use crate::ids::RITES_OF_SPRING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rites of Spring: Discard any number of cards. Search your library for up to that many basic land cards, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITES_OF_SPRING, "Rites of Spring", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: None,
            }
            .named("discarded"),
            Effect::Search {
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::named("discarded"),
                together: vec![],
                destination: CardDestination::Hand,
                shuffle: true,
            },
        ]),
    )
}
