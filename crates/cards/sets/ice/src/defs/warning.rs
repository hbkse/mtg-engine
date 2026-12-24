use crate::ids::WARNING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Warning: Prevent all combat damage that would be dealt by target attacking creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARNING, "Warning", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
    )
}
