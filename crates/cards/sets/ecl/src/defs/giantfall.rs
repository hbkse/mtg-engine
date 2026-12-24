use crate::helpers::*;
use crate::ids::GIANTFALL;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Giantfall: Choose one —
// • Target creature you control deals damage equal to its power to target creature an opponent controls.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIANTFALL, "Giantfall", "{1}{R}").modal(vec![
        (
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            deals_its(0, 1, Quantity::Power),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
