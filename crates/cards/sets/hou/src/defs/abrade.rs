use crate::ids::ABRADE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abrade: Choose one — Abrade deals 3 damage to target creature; or destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABRADE, "Abrade", "{1}{R}").modal(vec![
        (vec![TargetSpec::creature()], Effect::damage(3, 0)),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
