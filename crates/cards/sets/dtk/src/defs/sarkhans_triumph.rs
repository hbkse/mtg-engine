use crate::ids::SARKHANS_TRIUMPH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sarkhan's Triumph: Search your library for a Dragon creature card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SARKHANS_TRIUMPH, "Sarkhan's Triumph", "{2}{R}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .subtype("Dragon"),
            1,
            CardDestination::Hand,
        ),
    )
}
