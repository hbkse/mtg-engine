use crate::helpers::*;
use crate::ids::PROCRASTINATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Procrastinate: Tap target creature. Put twice X stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PROCRASTINATE, "Procrastinate", "{X}{U}").spell(
        vec![TargetSpec::creature()],
        tap_and_stun_counters(Objects::Target(0), Amount::Scaled(Box::new(Amount::X), 2)),
    )
}
