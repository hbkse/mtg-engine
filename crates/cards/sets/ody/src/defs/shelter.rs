use crate::helpers::*;
use crate::ids::SHELTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shelter: Target creature you control gains protection from the color of your choice until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHELTER, "Shelter", "{1}{W}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            gains_protection_from_chosen_color(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
