use crate::ids::REFOCUS;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Refocus: Untap target creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REFOCUS, "Refocus", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::Untap(Objects::Target(0)), Effect::draw(1)]),
    )
}
