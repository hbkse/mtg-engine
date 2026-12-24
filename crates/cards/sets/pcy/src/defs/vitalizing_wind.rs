use crate::helpers::*;
use crate::ids::VITALIZING_WIND;
use mtg_engine_core::card::CardDefinition;

// Vitalizing Wind: Creatures you control get +7/+7 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VITALIZING_WIND, "Vitalizing Wind", "{8}{G}")
        .spell(vec![], pump_team(7, 7))
}
