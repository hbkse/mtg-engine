use crate::ids::SUDDEN_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sudden Strike: Destroy target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_STRIKE, "Sudden Strike", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::Destroy(Objects::Target(0)),
    )
}
