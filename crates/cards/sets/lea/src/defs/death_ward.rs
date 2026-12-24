use crate::ids::DEATH_WARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Death Ward: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEATH_WARD, "Death Ward", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::regenerate(Objects::Target(0)),
    )
}
