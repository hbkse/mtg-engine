use crate::helpers::*;
use crate::ids::TRUMPET_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Trumpet Blast: Attacking creatures get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRUMPET_BLAST, "Trumpet Blast", "{2}{R}").spell(
        vec![],
        pump_all(ObjectFilter::creature().attacking(), Amount::Fixed(2)),
    )
}
