use crate::helpers::*;
use crate::ids::BOON_OF_SAFETY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Boon of Safety: Put a shield counter on target creature. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOON_OF_SAFETY, "Boon of Safety", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::shield(), 1),
            Effect::scry(1),
        ]),
    )
}
