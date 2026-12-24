use crate::ids::RAZAKETHS_RITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Razaketh's Rite: Search your library for a card, put that card into your hand, then shuffle.
// Cycling {B} ({B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAZAKETHS_RITE, "Razaketh's Rite", "{3}{B}{B}")
        .spell(
            vec![],
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
        )
        .with_ability(Ability::cycling("{B}"))
}
