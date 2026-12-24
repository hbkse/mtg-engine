use crate::ids::START_FROM_SCRATCH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Start from Scratch: Choose one —
// • Start from Scratch deals 1 damage to any target.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(START_FROM_SCRATCH, "Start from Scratch", "{2}{R}")
        .with_subtypes(&["Lesson"])
        .modal(vec![
            (vec![TargetSpec::any_target()], Effect::damage(1, 0)),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        ])
}
