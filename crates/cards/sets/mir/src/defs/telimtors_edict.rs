use crate::helpers::*;
use crate::ids::TELIMTORS_EDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Telim'Tor's Edict: Exile target permanent you own or control.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TELIMTORS_EDICT, "Telim'Tor's Edict", "{R}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().you_own(),
            ObjectFilter::permanent().you_control(),
        ]))],
        Effect::seq(vec![Effect::exile(Objects::Target(0)), draw_next_upkeep()]),
    )
}
