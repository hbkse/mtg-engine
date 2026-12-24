use crate::helpers::*;
use crate::ids::SAWBACK_MANTICORE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sawback Manticore: {4}: This creature gains flying until end of turn.
// {1}: This creature deals 2 damage to target attacking or blocking creature. Activate only if this creature is attacking or blocking and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAWBACK_MANTICORE,
        "Sawback Manticore",
        "{3}{R}{G}",
        &["Manticore"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{4}: This creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().in_combat(),
            }),
            once_per_turn: true,
            ..ActivatedAbility::new(
                vec![mana("{1}")],
                vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
                Effect::damage(2, 0),
            )
        })
        .with_text("{1}: This creature deals 2 damage to target attacking or blocking creature. Activate only if this creature is attacking or blocking and only once each turn."),
    )
}
