use crate::ids::TURTLES_FOREVER;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Turtles Forever: Search your library and/or outside the game for exactly four legendary creature cards you own with different names, then reveal those cards. An opponent chooses two of them. Put the chosen cards into your hand and shuffle the rest into your library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TURTLES_FOREVER, "Turtles Forever", "{3}{W}").spell(
        vec![],
        Effect::search_library_and_outside_game(
            ObjectFilter::card_in_library()
                .supertype(Supertype::Legendary)
                .with_type(CardType::Creature),
            4,
            true,
            // Rule 102.2: in a two-player game, "an opponent" is the other
            // player.
            PlayerRef::EachOpponent,
            2,
        ),
    )
}
