use crate::ids::SHOCKING_GRASP;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shocking Grasp: Target creature gets -2/-0 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHOCKING_GRASP, "Shocking Grasp", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -2, 0), Effect::draw(1)]),
    )
}
