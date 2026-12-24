use crate::ids::SHARD_CONVERGENCE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shard Convergence: Search your library for a Plains card, an Island card, a Swamp card, and a Mountain card. Reveal those cards, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHARD_CONVERGENCE, "Shard Convergence", "{3}{G}").spell(
        vec![],
        Effect::search_library_for_each(
            vec![
                ObjectFilter::card_in_library().subtype("Plains"),
                ObjectFilter::card_in_library().subtype("Island"),
                ObjectFilter::card_in_library().subtype("Swamp"),
                ObjectFilter::card_in_library().subtype("Mountain"),
            ],
            CardDestination::Hand,
        ),
    )
}
