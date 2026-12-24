use crate::helpers::*;
use crate::ids::PRECOGNITIVE_PERCEPTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Precognitive Perception: Draw three cards.
// Addendum — If you cast this spell during your main phase, instead scry 3, then draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        PRECOGNITIVE_PERCEPTION,
        "Precognitive Perception",
        "{3}{U}{U}",
    )
    .spell(
        vec![],
        Effect::if_else(
            addendum(),
            Effect::seq(vec![Effect::scry(3), Effect::draw(3)]),
            Effect::draw(3),
        ),
    )
}
