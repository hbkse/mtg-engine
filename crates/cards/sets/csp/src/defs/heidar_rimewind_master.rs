use crate::helpers::*;
use crate::ids::HEIDAR_RIMEWIND_MASTER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heidar, Rimewind Master: {2}, {T}: Return target permanent to its owner's hand. Activate only if you control four or more snow permanents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEIDAR_RIMEWIND_MASTER,
        "Heidar, Rimewind Master",
        "{4}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Activated(ActivatedAbility {
        text: Some("{2}, {T}: Return target permanent to its owner's hand. Activate only if you control four or more snow permanents.".into()),
        condition: Some(control_at_least(
            ObjectFilter::permanent().supertype(Supertype::Snow),
            4,
        )),
        ..ActivatedAbility::new(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
    }))
}
