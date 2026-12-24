use crate::ids::FIELD_TRIP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Field Trip: Search your library for a basic Forest card, put that card onto the battlefield tapped, then shuffle.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIELD_TRIP, "Field Trip", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library().subtype("Forest"),
                1,
                CardDestination::BattlefieldTapped,
            ),
            Effect::learn(),
        ]),
    )
}
