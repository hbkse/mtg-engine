use crate::ids::IDYLLIC_TUTOR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Idyllic Tutor: Search your library for an enchantment card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IDYLLIC_TUTOR, "Idyllic Tutor", "{2}{W}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Enchantment),
            1,
            CardDestination::Hand,
        ),
    )
}
