use crate::helpers::*;
use crate::ids::MOXITE_REFINERY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Moxite Refinery: {2}, {T}, Remove X counters from an artifact or creature you control: Choose one. Activate only as a sorcery.
// • Put X charge counters on target artifact.
// • Put X +1/+1 counters on target creature.
pub fn card() -> CardDefinition {
    let put_x = |on, counter| {
        SpellMode::new(
            vec![on],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter,
                count: Amount::X,
            },
        )
    };
    CardDefinition::artifact(MOXITE_REFINERY, "Moxite Refinery", "{2}").with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            modes: vec![
                put_x(
                    TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact)),
                    named("charge"),
                ),
                put_x(TargetSpec::creature(), CounterKind::PlusOnePlusOne),
            ],
            ..ActivatedAbility::new(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::remove_counters_from_one(
                        ObjectFilter::permanent()
                            .any_type(&[CardType::Artifact, CardType::Creature])
                            .you_control(),
                        None,
                        Amount::X,
                    ),
                ],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("{2}, {T}, Remove X counters from an artifact or creature you control: Choose one. Activate only as a sorcery."),
    )
}
