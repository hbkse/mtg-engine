use crate::ids::SEEK_THE_HORIZON;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Seek the Horizon: Search your library for up to three basic land cards, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEEK_THE_HORIZON, "Seek the Horizon", "{3}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .with_type(CardType::Land)
                .supertype(Supertype::Basic),
            3,
            CardDestination::Hand,
        ),
    )
}
