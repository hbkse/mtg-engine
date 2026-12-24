use crate::helpers::*;
use crate::ids::BANNERS_RAISED;
use mtg_engine_core::card::*;

// Banners Raised: Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BANNERS_RAISED, "Banners Raised", "{R}").spell(vec![], pump_team(1, 0))
}
