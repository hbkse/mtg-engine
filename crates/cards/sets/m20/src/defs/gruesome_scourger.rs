use crate::helpers::*;
use crate::ids::GRUESOME_SCOURGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, TargetFilter, TargetSpec};

// Gruesome Scourger: When this creature enters, it deals damage to target opponent or planeswalker equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRUESOME_SCOURGER,
        "Gruesome Scourger",
        "{3}{B}{B}",
        &["Orc", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(planeswalker()),
            ]))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(creatures_you_control()),
            },
        )
        .with_text("When this creature enters, it deals damage to target opponent or planeswalker equal to the number of creatures you control."),
    )
}
