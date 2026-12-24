use crate::helpers::*;
use crate::ids::TRANQUILIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Tranquilize: Tap target creature an opponent controls and put three stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRANQUILIZE, "Tranquilize", "{1}{U}").spell(
        vec![TargetSpec::creature().opponent_controls()],
        tap_and_stun_counters(Objects::Target(0), Amount::Fixed(3)),
    )
}
