use crate::helpers::*;
use crate::ids::SUPLEX;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Suplex: Choose one —
// • Suplex deals 3 damage to target creature. If that creature would die this turn, exile it instead.
// • Exile target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUPLEX, "Suplex", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![exile_instead_of_dying(0), Effect::damage(3, 0)]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::exile(Objects::Target(0)),
        ),
    ])
}
