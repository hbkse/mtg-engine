use crate::ids::BILBOS_DEADLY_SLICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bilbo's Deadly Slice: Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BILBOS_DEADLY_SLICE, "Bilbo's Deadly Slice", "{1}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}
