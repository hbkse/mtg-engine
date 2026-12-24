use crate::ids::FIREMINDS_FORESIGHT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Firemind's Foresight: Search your library for an instant card with mana value 3, reveal it, and put it into your hand. Then repeat this process for instant cards with mana values 2 and 1. Then shuffle.
pub fn card() -> CardDefinition {
    let find = |mv: u32| {
        Effect::search_library(
            ObjectFilter::card_in_library()
                .with_type(CardType::Instant)
                .mana_value(mv),
            1,
            CardDestination::Hand,
        )
        .without_shuffle()
    };
    CardDefinition::instant(FIREMINDS_FORESIGHT, "Firemind's Foresight", "{5}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            find(3),
            find(2),
            find(1),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]),
    )
}
