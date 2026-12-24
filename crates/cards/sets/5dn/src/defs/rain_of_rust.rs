use crate::helpers::*;
use crate::ids::RAIN_OF_RUST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Rain of Rust: Choose one —
// • Destroy target artifact.
// • Destroy target land.
// Entwine {3}{R} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAIN_OF_RUST, "Rain of Rust", "{3}{R}{R}")
        .with_ability(Ability::entwine("{3}{R}"))
        .modal(vec![
            (
                vec![TargetSpec::object(artifact())],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(land())],
                Effect::Destroy(Objects::Target(0)),
            ),
        ])
}
