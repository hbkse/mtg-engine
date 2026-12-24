use crate::ids::NULL_ELEMENTAL_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Null Elemental Blast: Choose one —
// • Counter target multicolored spell.
// • Destroy target multicolored permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NULL_ELEMENTAL_BLAST, "Null Elemental Blast", "{C}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::spell().multicolored())],
            Effect::counter(0),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::permanent().multicolored())],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
