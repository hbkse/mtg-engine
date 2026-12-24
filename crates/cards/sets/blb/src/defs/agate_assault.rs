use crate::helpers::*;
use crate::ids::AGATE_ASSAULT;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Agate Assault: Choose one —
// • Agate Assault deals 4 damage to target creature. If that creature would die this turn, exile it instead.
// • Exile target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AGATE_ASSAULT, "Agate Assault", "{2}{R}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::damage(4, 0), exile_instead_of_dying(0)]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            Effect::exile(Objects::Target(0)),
        ),
    ])
}
