use crate::helpers::*;
use crate::ids::THIRSTING_ROOTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// Thirsting Roots: Choose one —
// • Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// • Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THIRSTING_ROOTS, "Thirsting Roots", "{G}").modal(vec![
        (vec![], search_basic_lands(1, CardDestination::Hand)),
        (vec![], Effect::Proliferate),
    ])
}
