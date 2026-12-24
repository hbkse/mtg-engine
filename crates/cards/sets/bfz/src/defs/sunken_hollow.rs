use crate::helpers::*;
use crate::ids::SUNKEN_HOLLOW;
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::target::ObjectFilter;

// Sunken Hollow: ({T}: Add {U} or {B}.)
// This land enters tapped unless you control two or more basic lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(SUNKEN_HOLLOW, "Sunken Hollow")
        .with_subtypes(&["Island", "Swamp"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent().with_type(Land).supertype(Basic),
            2,
        )))
}
