use crate::ids::TERMINATE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Terminate: Destroy target creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TERMINATE, "Terminate", "{B}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
