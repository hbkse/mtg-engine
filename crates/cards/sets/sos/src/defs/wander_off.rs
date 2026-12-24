use crate::ids::WANDER_OFF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wander Off: Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WANDER_OFF, "Wander Off", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::exile(Objects::Target(0)),
    )
}
