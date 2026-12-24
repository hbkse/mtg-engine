use crate::helpers::*;
use crate::ids::ANCIENT_HELLKITE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Ancient Hellkite: Flying
// {R}: This creature deals 1 damage to target creature defending player controls. Activate only if this creature is attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCIENT_HELLKITE,
        "Ancient Hellkite",
        "{4}{R}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().attacking(),
            }),
            ..ActivatedAbility::new(
                vec![mana("{R}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )],
                Effect::damage(1, 0),
            )
        })
        .with_text("{R}: This creature deals 1 damage to target creature defending player controls. Activate only if this creature is attacking."),
    )
}
