use crate::helpers::*;
use crate::ids::GOLDNIGHT_COMMANDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Goldnight Commander: Whenever another creature you control enters, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLDNIGHT_COMMANDER, "Goldnight Commander", "{3}{W}", &["Human", "Cleric", "Soldier"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().other()),
                vec![],
                pump_team(1, 1),
            )
            .with_text("Whenever another creature you control enters, creatures you control get +1/+1 until end of turn."),
        )
}
