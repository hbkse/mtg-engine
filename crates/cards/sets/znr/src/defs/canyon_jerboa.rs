use crate::helpers::*;
use crate::ids::CANYON_JERBOA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Canyon Jerboa: Landfall — Whenever a land you control enters, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANYON_JERBOA, "Canyon Jerboa", "{2}{W}", &["Mouse"], 1, 2)
        .with_ability(
            Ability::triggered(landfall(), vec![], pump_team(1, 1)).with_text(
                "Landfall — Whenever a land you control enters, creatures you control get +1/+1 until end of turn.",
            ),
        )
}
