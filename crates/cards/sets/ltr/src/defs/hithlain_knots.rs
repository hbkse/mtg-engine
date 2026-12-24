use crate::ids::HITHLAIN_KNOTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hithlain Knots: Tap target creature. Scry 1.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HITHLAIN_KNOTS, "Hithlain Knots", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::scry(1),
            Effect::draw(1),
        ]),
    )
}
