use crate::ids::INTO_THE_NORTH;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Into the North: Search your library for a snow land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INTO_THE_NORTH, "Into the North", "{1}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .with_type(CardType::Land)
                .supertype(Supertype::Snow),
            1,
            CardDestination::BattlefieldTapped,
        ),
    )
}
