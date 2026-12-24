use crate::ids::PRESSURE_POINT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pressure Point: Tap target creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRESSURE_POINT, "Pressure Point", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::Tap(Objects::Target(0)), Effect::draw(1)]),
    )
}
