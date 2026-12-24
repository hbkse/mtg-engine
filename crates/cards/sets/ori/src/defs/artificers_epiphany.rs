use crate::helpers::*;
use crate::ids::ARTIFICERS_EPIPHANY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Artificer's Epiphany: Draw two cards. If you control no artifacts, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARTIFICERS_EPIPHANY, "Artificer's Epiphany", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::when(
                Condition::Not(Box::new(control_at_least(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    1,
                ))),
                discard(1),
            ),
        ]),
    )
}
