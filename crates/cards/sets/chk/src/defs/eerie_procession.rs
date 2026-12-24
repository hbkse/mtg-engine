use crate::ids::EERIE_PROCESSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Eerie Procession: Search your library for an Arcane card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EERIE_PROCESSION, "Eerie Procession", "{2}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Arcane"),
                1,
                CardDestination::Hand,
            ),
        )
}
