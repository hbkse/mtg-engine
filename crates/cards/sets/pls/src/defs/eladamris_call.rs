use crate::ids::ELADAMRIS_CALL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Eladamri's Call: Search your library for a creature card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELADAMRIS_CALL, "Eladamri's Call", "{G}{W}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Creature),
            1,
            CardDestination::Hand,
        ),
    )
}
