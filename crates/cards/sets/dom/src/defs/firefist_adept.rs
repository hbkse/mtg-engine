use crate::helpers::*;
use crate::ids::FIREFIST_ADEPT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Firefist Adept: When this creature enters, it deals X damage to target creature an opponent controls, where X is the number of Wizards you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREFIST_ADEPT,
        "Firefist Adept",
        "{4}{R}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Wizard").you_control()),
            },
        )
        .with_text("When this creature enters, it deals X damage to target creature an opponent controls, where X is the number of Wizards you control."),
    )
}
