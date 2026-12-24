use crate::ids::SOLVE_THE_EQUATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Solve the Equation: Search your library for an instant or sorcery card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOLVE_THE_EQUATION, "Solve the Equation", "{2}{U}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().any_type(&[
                mtg_engine_core::card::CardType::Instant,
                mtg_engine_core::card::CardType::Sorcery,
            ]),
            1,
            CardDestination::Hand,
        ),
    )
}
