use crate::helpers::*;
use crate::ids::COORDINATED_CHARGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Coordinated Charge: Creatures you control get +2/+1 until end of turn.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::instant(COORDINATED_CHARGE, "Coordinated Charge", "{4}{W}")
        .with_ability(Ability::cycling("{2}"))
        .spell(vec![], pump_team(2, 1))
}
