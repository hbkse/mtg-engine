use crate::helpers::*;
use crate::ids::ACADEMY_JOURNEYMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Academy Journeymage: This spell costs {1} less to cast if you control a Wizard.
// When this creature enters, return target creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACADEMY_JOURNEYMAGE,
        "Academy Journeymage",
        "{4}{U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: None,
        condition: Some(you_control_one(
            ObjectFilter::permanent().subtype("Wizard").you_control(),
        )),
    })
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target creature an opponent controls to its owner's hand."),
    )
}
