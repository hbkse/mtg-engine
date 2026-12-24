use crate::ids::GAEAS_BOUNTY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Gaea's Bounty: Search your library for up to two Forest cards, reveal those cards, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GAEAS_BOUNTY, "Gaea's Bounty", "{2}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().subtype("Forest"),
            2,
            CardDestination::Hand,
        ),
    )
}
