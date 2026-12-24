use crate::helpers::*;
use crate::ids::LEGERDEMAIN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, SharedQuality, TargetSpec};

// Legerdemain: Exchange control of target artifact or creature and another target permanent that shares one of those types with it. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    let first = || ObjectFilter::permanent().with(Predicate::IsTarget(0));
    let sharing = |t: CardType| {
        ObjectFilter::permanent()
            .with_type(t)
            .shares(SharedQuality::CardType, first().with_type(t))
    };
    CardDefinition::sorcery(LEGERDEMAIN, "Legerdemain", "{2}{U}{U}")
        // Rule 701.12b: exchanged only if both can change control.
        .spell(
            vec![
                TargetSpec::object(artifact_or_creature()),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_of(vec![
                            sharing(CardType::Artifact),
                            sharing(CardType::Creature),
                        ])
                        .other_than_target(0),
                ),
            ],
            Effect::ExchangeControl {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        )
}
