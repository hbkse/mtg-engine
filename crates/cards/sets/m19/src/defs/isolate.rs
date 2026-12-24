use crate::ids::ISOLATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Isolate: Exile target permanent with mana value 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ISOLATE, "Isolate", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().mana_value(1))],
        Effect::exile(Objects::Target(0)),
    )
}
