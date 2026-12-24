use crate::ids::PLEA_FOR_GUIDANCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Plea for Guidance: Search your library for up to two enchantment cards, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLEA_FOR_GUIDANCE, "Plea for Guidance", "{5}{W}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Enchantment),
            2,
            CardDestination::Hand,
        ),
    )
}
