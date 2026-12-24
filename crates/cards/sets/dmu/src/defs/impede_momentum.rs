use crate::helpers::*;
use crate::ids::IMPEDE_MOMENTUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Impede Momentum: Tap target creature and put three stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMPEDE_MOMENTUM, "Impede Momentum", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            tap_and_stun_counters(Objects::Target(0), 3.into()),
            Effect::scry(1),
        ]),
    )
}
