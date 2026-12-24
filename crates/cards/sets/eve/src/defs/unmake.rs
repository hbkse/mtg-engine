use crate::ids::UNMAKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unmake: Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNMAKE, "Unmake", "{W/B}{W/B}{W/B}").spell(
        vec![TargetSpec::creature()],
        Effect::exile(Objects::Target(0)),
    )
}
