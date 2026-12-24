use crate::helpers::*;
use crate::ids::JACES_TRIUMPH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Jace's Triumph: Draw two cards. If you control a Jace planeswalker, draw three cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JACES_TRIUMPH, "Jace's Triumph", "{2}{U}").spell(
        vec![],
        Effect::if_else(
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Jace"),
                1,
            ),
            Effect::draw(3),
            Effect::draw(2),
        ),
    )
}
