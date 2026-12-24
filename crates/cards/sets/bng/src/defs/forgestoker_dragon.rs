use crate::helpers::*;
use crate::ids::FORGESTOKER_DRAGON;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forgestoker Dragon: Flying
// {1}{R}: This creature deals 1 damage to target creature. That creature can't block this combat. Activate only if this creature is attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORGESTOKER_DRAGON,
        "Forgestoker Dragon",
        "{4}{R}{R}",
        &["Dragon"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().attacking(),
            }),
            ..ActivatedAbility::new(
                vec![mana("{1}{R}")],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::damage(1, 0),
                    Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                        Objects::Target(0),
                        Restriction::CantBlock,
                    ))),
                ]),
            )
        })
        .with_text("{1}{R}: This creature deals 1 damage to target creature. That creature can't block this combat. Activate only if this creature is attacking."),
    )
}
