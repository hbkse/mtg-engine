use crate::helpers::*;
use crate::ids::EVASIVE_MANEUVERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Evasive Maneuvers: Target blocking creature you control gets +2/+2 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EVASIVE_MANEUVERS, "Evasive Maneuvers", "{W}").spell(
        vec![TargetSpec::object(creatures_you_control().is_blocking())],
        Effect::seq(vec![
            Effect::pump(Objects::Target(0), 2, 2),
            Effect::draw(1),
        ]),
    )
}
