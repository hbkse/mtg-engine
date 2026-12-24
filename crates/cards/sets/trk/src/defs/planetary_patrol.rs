use crate::helpers::*;
use crate::ids::PLANETARY_PATROL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Planetary Patrol: Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLANETARY_PATROL, "Planetary Patrol", "{1}{R}", &["Scout"], 2, 2)
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::pump_self(1, 1))
                .with_text("Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn."),
        )
}
