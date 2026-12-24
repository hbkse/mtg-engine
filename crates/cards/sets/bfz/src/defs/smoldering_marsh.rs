use crate::helpers::*;
use crate::ids::SMOLDERING_MARSH;
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::target::ObjectFilter;

// Smoldering Marsh: ({T}: Add {B} or {R}.)
// This land enters tapped unless you control two or more basic lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(SMOLDERING_MARSH, "Smoldering Marsh")
        .with_subtypes(&["Swamp", "Mountain"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent().with_type(Land).supertype(Basic),
            2,
        )))
}
