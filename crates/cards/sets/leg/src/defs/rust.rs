use crate::ids::RUST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Rust: Counter target activated ability from an artifact source.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUST, "Rust", "{G}").spell(
        vec![TargetSpec::with_filter(
            TargetFilter::stack_ability(ControllerFilter::Any)
                .activated_only()
                .from_source(ObjectFilter::permanent().with_type(CardType::Artifact)),
        )],
        Effect::counter(0),
    )
}
