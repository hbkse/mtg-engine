use crate::helpers::*;
use crate::ids::INVOLUNTARY_COOLDOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Involuntary Cooldown: Tap up to two target artifacts and/or creatures. Put two stun counters on each of them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INVOLUNTARY_COOLDOWN, "Involuntary Cooldown", "{3}{U}").spell(
        vec![TargetSpec::object(artifact_or_creature()).up_to(Amount::Fixed(2))],
        tap_and_stun_counters(Objects::EachTarget, Amount::Fixed(2)),
    )
}
