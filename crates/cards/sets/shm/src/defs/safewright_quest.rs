use crate::ids::SAFEWRIGHT_QUEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Safewright Quest: Search your library for a Forest or Plains card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAFEWRIGHT_QUEST, "Safewright Quest", "{G/W}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .subtype("Forest")
                .subtype("Plains"),
            1,
            CardDestination::Hand,
        ),
    )
}
