use crate::ids::FLESH_TO_DUST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flesh to Dust: Destroy target creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLESH_TO_DUST, "Flesh to Dust", "{3}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
