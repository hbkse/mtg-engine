use crate::helpers::*;
use crate::ids::SPAWN_OF_THRAXES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spawn of Thraxes: Flying
// When this creature enters, it deals damage to any target equal to the number of Mountains you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPAWN_OF_THRAXES,
        "Spawn of Thraxes",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Mountain").you_control()),
            },
        )
        .with_text("When this creature enters, it deals damage to any target equal to the number of Mountains you control."),
    )
}
