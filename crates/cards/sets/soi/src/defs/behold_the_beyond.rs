use crate::ids::BEHOLD_THE_BEYOND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Behold the Beyond: Discard your hand. Search your library for three cards, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BEHOLD_THE_BEYOND, "Behold the Beyond", "{5}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            },
            Effect::search_library(ObjectFilter::card_in_library(), 3, CardDestination::Hand),
        ]),
    )
}
