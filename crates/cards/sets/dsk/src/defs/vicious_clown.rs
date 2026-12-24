use crate::helpers::*;
use crate::ids::VICIOUS_CLOWN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vicious Clown: Whenever another creature you control with power 2 or less enters, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VICIOUS_CLOWN, "Vicious Clown", "{2}{R}", &["Human", "Clown"], 2, 3)
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().other().max_power(2)),
                vec![],
                Effect::pump_self(2, 0),
            )
            .with_text("Whenever another creature you control with power 2 or less enters, this creature gets +2/+0 until end of turn."),
        )
}
