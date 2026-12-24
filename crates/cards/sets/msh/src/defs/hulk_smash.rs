use crate::helpers::*;
use crate::ids::HULK_SMASH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// HULK SMASH!: Teamwork 4 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 4 or more.)
// Choose one. If this spell was cast using teamwork, choose both instead.
// • Destroy target noncreature artifact.
// • Target creature you control deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HULK_SMASH, "HULK SMASH!", "{1}{R}")
        .with_ability(Ability::teamwork(4))
        .modal(vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(Artifact)
                        .not_type(Creature),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::creature().opponent_controls(),
                ],
                deals_its(0, 1, Quantity::Power),
            ),
        ])
        .choosing_with_teamwork(2)
}
