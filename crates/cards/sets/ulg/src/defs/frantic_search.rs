use crate::helpers::*;
use crate::ids::FRANTIC_SEARCH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Frantic Search: Draw two cards, then discard two cards. Untap up to three lands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRANTIC_SEARCH, "Frantic Search", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            discard(2),
            Effect::UntapUpTo {
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                max: 3,
            },
        ]),
    )
}
