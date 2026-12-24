use crate::helpers::*;
use crate::ids::SPHINXS_INSIGHT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Sphinx's Insight: Draw two cards.
// Addendum — If you cast this spell during your main phase, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPHINXS_INSIGHT, "Sphinx's Insight", "{2}{W}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::when(addendum(), Effect::gain_life(2)),
        ]),
    )
}
