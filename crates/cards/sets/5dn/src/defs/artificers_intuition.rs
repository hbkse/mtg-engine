use crate::helpers::*;
use crate::ids::ARTIFICERS_INTUITION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Artificer's Intuition: {U}, Discard an artifact card: Search your library for an artifact card with mana value 1 or less, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARTIFICERS_INTUITION, "Artificer's Intuition", "{1}{U}")
.with_ability(Ability::activated(vec![mana("{U}"), Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Artifact))], vec![], Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Artifact).max_mana_value(1), 1, CardDestination::Hand)).with_text("{U}, Discard an artifact card: Search your library for an artifact card with mana value 1 or less, reveal it, put it into your hand, then shuffle."))
}
