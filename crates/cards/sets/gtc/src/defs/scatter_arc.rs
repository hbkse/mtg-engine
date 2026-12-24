use crate::helpers::*;
use crate::ids::SCATTER_ARC;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Scatter Arc: Counter target noncreature spell.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCATTER_ARC, "Scatter Arc", "{3}{U}").spell(
        vec![TargetSpec::object(noncreature_spell())],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}
