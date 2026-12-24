use crate::helpers::*;
use crate::ids::TEZZERETS_AMBITION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Tezzeret's Ambition: Draw three cards. If you control no artifacts, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEZZERETS_AMBITION, "Tezzeret's Ambition", "{3}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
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
