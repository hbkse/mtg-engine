use crate::helpers::*;
use crate::ids::SLIGHT_MALFUNCTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slight Malfunction: Choose one —
// • Destroy target artifact.
// • Roll a six-sided die. When you do, Slight Malfunction deals 1 damage to each of up to X target creatures, where X is the result.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SLIGHT_MALFUNCTION, "Slight Malfunction", "{1}{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::roll_die(6, vec![]).named("result"),
                // Rule 603.12.
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature().up_to(Amount::named("result"))],
                    effect: Box::new(Effect::damage(1, DamageTo::EachTarget)),
                },
            ]),
        ),
    ])
}
