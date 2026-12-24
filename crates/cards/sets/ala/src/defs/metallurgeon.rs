use crate::helpers::*;
use crate::ids::METALLURGEON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Metallurgeon: {W}, {T}: Regenerate target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METALLURGEON,
        "Metallurgeon",
        "{1}{W}",
        &["Human", "Artificer"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Regenerate target artifact."),
    )
}
