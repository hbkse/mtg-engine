use crate::helpers::{create_ally, creatures_you_control};
use crate::ids::SUKI_COURAGEOUS_RESCUER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Suki, Courageous Rescuer: Other creatures you control get +1/+0.
// Whenever another permanent you control leaves the battlefield during your turn, create a 1/1 white Ally creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUKI_COURAGEOUS_RESCUER,
        "Suki, Courageous Rescuer",
        "{1}{W}{W}",
        &["Human", "Warrior", "Ally"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 0))
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::While {
                trigger: Box::new(Trigger::leaves_battlefield(
                    ObjectFilter::permanent().you_control().other(),
                )),
                condition: Condition::YourTurn,
            },
            vec![],
            create_ally(1),
        )
        .with_text("Whenever another permanent you control leaves the battlefield during your turn, create a 1/1 white Ally creature token. This ability triggers only once each turn."),
    )
}
