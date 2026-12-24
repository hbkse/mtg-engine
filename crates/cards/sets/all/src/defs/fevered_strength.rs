use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::FEVERED_STRENGTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fevered Strength: Target creature gets +2/+0 until end of turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEVERED_STRENGTH, "Fevered Strength", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        then_draw_next_upkeep(Effect::pump(Objects::Target(0), 2, 0)),
    )
}
