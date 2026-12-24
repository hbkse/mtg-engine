use crate::helpers::*;
use crate::ids::BLOOD_TITHE;
use mtg_engine_core::card::CardDefinition;

// Blood Tithe: Each opponent loses 3 life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLOOD_TITHE, "Blood Tithe", "{3}{B}").spell(vec![], drain_that_much(3))
}
