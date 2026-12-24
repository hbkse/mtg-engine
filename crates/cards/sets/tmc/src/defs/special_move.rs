use crate::helpers::*;
use crate::ids::SPECIAL_MOVE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Special Move: Choose two —
// • Jump Kick — Destroy target artifact.
// • Dash Attack — Put two +1/+1 counters on target attacking or blocking creature you control.
// • Foot Toss — Target creature you control deals damage equal to its power to any other target. Then sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPECIAL_MOVE, "Special Move", "{2}{R}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(creatures_you_control().in_combat())],
                plus_one(Objects::Target(0), 2),
            ),
            (
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::any_target().different_from_target(0),
                ],
                Effect::seq(vec![
                    deals_its(0, 1, Quantity::Power),
                    Effect::sacrifice(Objects::Target(0)),
                ]),
            ),
        ],
    )
}
