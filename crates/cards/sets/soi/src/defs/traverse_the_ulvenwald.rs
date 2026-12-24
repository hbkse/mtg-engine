use crate::helpers::*;
use crate::ids::TRAVERSE_THE_ULVENWALD;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Traverse the Ulvenwald: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// Delirium — If there are four or more card types among cards in your graveyard, instead search your library for a creature or land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAVERSE_THE_ULVENWALD, "Traverse the Ulvenwald", "{G}").spell(
        vec![],
        Effect::If {
            condition: delirium(),
            then: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().any_type(&[CardType::Creature, CardType::Land]),
                1,
                CardDestination::Hand,
            )),
            otherwise: Some(Box::new(Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::Hand,
            ))),
        },
    )
}
