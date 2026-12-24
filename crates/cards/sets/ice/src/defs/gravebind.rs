use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::GRAVEBIND;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gravebind: Target creature can't be regenerated this turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRAVEBIND, "Gravebind", "{B}").spell(
        vec![TargetSpec::creature()],
        then_draw_next_upkeep(Effect::restrict(
            Objects::Target(0),
            Restriction::CantBeRegenerated,
        )),
    )
}
