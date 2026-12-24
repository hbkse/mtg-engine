use crate::helpers::*;
use crate::ids::BRAIDWOOD_SEXTANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Braidwood Sextant: {2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BRAIDWOOD_SEXTANT, "Braidwood Sextant", "{1}")
.with_ability(Ability::activated(vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis], vec![], Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Land).supertype(Supertype::Basic), 1, CardDestination::Hand)).with_text("{2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal that card, put it into your hand, then shuffle."))
}
