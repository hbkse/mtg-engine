use crate::helpers::*;
use crate::ids::VALOR_IN_AKROS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Valor in Akros: Whenever a creature you control enters, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VALOR_IN_AKROS, "Valor in Akros", "{3}{W}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![],
            pump_team(1, 1),
        )
        .with_text("Whenever a creature you control enters, creatures you control get +1/+1 until end of turn."),
    )
}
