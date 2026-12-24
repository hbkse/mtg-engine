use crate::ids::MASTERMINDS_ACQUISITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mastermind's Acquisition: Choose one —
// • Search your library for a card, put it into your hand, then shuffle.
// • Put a card you own from outside the game into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        MASTERMINDS_ACQUISITION,
        "Mastermind's Acquisition",
        "{2}{B}{B}",
    )
    .modal(vec![
        (
            vec![],
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
        ),
        (
            vec![],
            // Rule 400.11b: a card from outside the game.
            Effect::from_outside_game_to_hand(ObjectFilter::in_zone(FilterZone::Any)),
        ),
    ])
}
