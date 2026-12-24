use crate::ids::SCOUTING_TREK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Scouting Trek: Search your library for any number of basic land cards, reveal those cards, then shuffle and put them on top.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCOUTING_TREK, "Scouting Trek", "{1}{G}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::basic_land_card_in_library(),
            u32::MAX,
            CardDestination::TopOfLibrary,
        ),
    )
}
