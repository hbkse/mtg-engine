use crate::helpers::*;
use crate::ids::PORE_OVER_THE_PAGES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pore Over the Pages: Draw three cards, untap up to two lands, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PORE_OVER_THE_PAGES, "Pore Over the Pages", "{3}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::UntapUpTo {
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                max: 2,
            },
            discard(1),
        ]),
    )
}
