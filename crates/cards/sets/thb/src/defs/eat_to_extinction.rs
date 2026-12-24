use crate::ids::EAT_TO_EXTINCTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Eat to Extinction: Exile target creature or planeswalker. Surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EAT_TO_EXTINCTION, "Eat to Extinction", "{3}{B}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::surveil(1)]),
    )
}
