use crate::ids::CONTRADICT;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Contradict: Counter target spell.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONTRADICT, "Contradict", "{3}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}
