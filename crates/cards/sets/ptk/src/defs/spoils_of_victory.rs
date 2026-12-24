use crate::ids::SPOILS_OF_VICTORY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Spoils of Victory: Search your library for a Plains, Island, Swamp, Mountain, or Forest card and put that card onto the battlefield. Then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPOILS_OF_VICTORY, "Spoils of Victory", "{2}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .subtype("Plains")
                .subtype("Island")
                .subtype("Swamp")
                .subtype("Mountain")
                .subtype("Forest"),
            1,
            CardDestination::Battlefield,
        ),
    )
}
