use crate::helpers::*;
use crate::ids::SET_PHASERS_TO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Set Phasers to . . .: Choose one —
// • Stun — Tap target creature and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// • Kill — This spell deals 3 damage to target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SET_PHASERS_TO, "Set Phasers to . . .", "{W}").modal(vec![
        (
            vec![TargetSpec::creature()],
            tap_and_stun(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::damage(3, 0),
        ),
    ])
}
