use crate::helpers::*;
use crate::ids::NISSAS_TRIUMPH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nissa's Triumph: Search your library for up to two basic Forest cards. If you control a Nissa planeswalker, instead search your library for up to three land cards. Reveal those cards, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NISSAS_TRIUMPH, "Nissa's Triumph", "{G}{G}").spell(
        vec![],
        Effect::if_else(
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Nissa"),
                1,
            ),
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Land),
                3,
                CardDestination::Hand,
            ),
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .subtype("Forest")
                    .supertype(mtg_engine_core::card::Supertype::Basic),
                2,
                CardDestination::Hand,
            ),
        ),
    )
}
