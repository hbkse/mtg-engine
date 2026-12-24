use crate::helpers::*;
use crate::ids::RIMEWIND_CRYOMANCER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Rimewind Cryomancer: {1}, {T}: Counter target activated ability. Activate only if you control four or more snow permanents. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIMEWIND_CRYOMANCER,
        "Rimewind Cryomancer",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        text: Some("{1}, {T}: Counter target activated ability. Activate only if you control four or more snow permanents.".into()),
        condition: Some(control_at_least(
            ObjectFilter::permanent().supertype(Supertype::Snow),
            4,
        )),
        ..ActivatedAbility::new(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::with_filter(
                TargetFilter::stack_ability(ControllerFilter::Any).activated_only(),
            )],
            Effect::counter(0),
        )
    }))
}
