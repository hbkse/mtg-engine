use crate::ids::SKYSHROUD_CLAIM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Skyshroud Claim: Search your library for up to two Forest cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKYSHROUD_CLAIM, "Skyshroud Claim", "{3}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().subtype("Forest"),
            2,
            CardDestination::Battlefield,
        ),
    )
}
