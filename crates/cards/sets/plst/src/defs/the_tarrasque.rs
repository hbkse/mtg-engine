use crate::helpers::*;
use crate::ids::THE_TARRASQUE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Tarrasque: The Tarrasque has haste and ward {10} as long as it was cast.
// Whenever The Tarrasque attacks, it fights target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_TARRASQUE,
        "The Tarrasque",
        "{6}{G}{G}{G}",
        &["Dinosaur"],
        10,
        10,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::WasCast,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::WasCast,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::ward("{10}", 0)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text(
            "Whenever The Tarrasque attacks, it fights target creature defending player controls.",
        ),
    )
}
