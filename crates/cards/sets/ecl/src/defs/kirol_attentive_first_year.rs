use crate::helpers::creatures_you_control;
use crate::ids::KIROL_ATTENTIVE_FIRST_YEAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kirol, Attentive First-Year: Tap two untapped creatures you control: Copy target triggered ability you control. You may choose new targets for the copy. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIROL_ATTENTIVE_FIRST_YEAR,
        "Kirol, Attentive First-Year",
        "{1}{R/W}{R/W}",
        &["Vampire", "Cleric"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated_once_per_turn(
            vec![Cost::tap_matching(creatures_you_control().tapped(false), 2)],
            vec![TargetSpec::own_stack_ability(true)],
            Effect::CopyAbility { target: Objects::Target(0) },
        )
        .with_text("Tap two untapped creatures you control: Copy target triggered ability you control. You may choose new targets for the copy. Activate only once each turn."),
    )
}
