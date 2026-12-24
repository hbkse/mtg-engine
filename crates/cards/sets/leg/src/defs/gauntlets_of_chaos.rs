use crate::helpers::*;
use crate::ids::GAUNTLETS_OF_CHAOS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, SharedQuality, TargetSpec};

// Gauntlets of Chaos: {5}, Sacrifice this artifact: Exchange control of target artifact, creature, or land you control and target permanent an opponent controls that shares one of those types with it. If those permanents are exchanged this way, destroy all Auras attached to them.
pub fn card() -> CardDefinition {
    let types = [CardType::Artifact, CardType::Creature, CardType::Land];
    let first = || ObjectFilter::permanent().with(Predicate::IsTarget(0));
    // Rule 601.2c: the first target is chosen first; the second shares one
    // of the listed types with it.
    let sharing: Vec<ObjectFilter> = types
        .iter()
        .map(|t| {
            ObjectFilter::permanent()
                .with_type(*t)
                .shares(SharedQuality::CardType, first().with_type(*t))
        })
        .collect();
    CardDefinition::artifact(GAUNTLETS_OF_CHAOS, "Gauntlets of Chaos", "{5}").with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::SacrificeThis],
            vec![
                TargetSpec::object(ObjectFilter::permanent().any_type(&types).you_control()),
                TargetSpec::object(ObjectFilter::permanent().opponent_controls().any_of(sharing)),
            ],
            Effect::seq(vec![
                // Rule 701.12b: exchanged only if both still exist and
                // can change control.
                Effect::ExchangeControl {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                }.named("exchanged"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exchanged"),
                        n: 1,
                    },
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent().subtype("Aura").attached_to(
                            ObjectFilter::permanent().any_of(vec![
                                first(),
                                ObjectFilter::permanent().with(Predicate::IsTarget(1)),
                            ]),
                        ),
                    )),
                ),
            ]),
        )
        .with_text("{5}, Sacrifice this artifact: Exchange control of target artifact, creature, or land you control and target permanent an opponent controls that shares one of those types with it. If those permanents are exchanged this way, destroy all Auras attached to them."),
    )
}
