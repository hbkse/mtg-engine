use crate::helpers::*;
use crate::ids::RIMEWIND_TASKMAGE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rimewind Taskmage: {1}, {T}: You may tap or untap target permanent. Activate only if you control four or more snow permanents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIMEWIND_TASKMAGE,
        "Rimewind Taskmage",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        text: Some("{1}, {T}: You may tap or untap target permanent. Activate only if you control four or more snow permanents.".into()),
        condition: Some(control_at_least(
            ObjectFilter::permanent().supertype(Supertype::Snow),
            4,
        )),
        ..ActivatedAbility::new(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
    }))
}
