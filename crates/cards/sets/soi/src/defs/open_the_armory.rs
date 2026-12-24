use crate::ids::OPEN_THE_ARMORY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Open the Armory: Search your library for an Aura or Equipment card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OPEN_THE_ARMORY, "Open the Armory", "{1}{W}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().any_of(vec![
                ObjectFilter::card_in_library().subtype("Aura"),
                ObjectFilter::card_in_library().subtype("Equipment"),
            ]),
            1,
            CardDestination::Hand,
        ),
    )
}
