use crate::helpers::*;
use crate::ids::PRAIRIE_STREAM;
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::target::ObjectFilter;

// Prairie Stream: ({T}: Add {W} or {U}.)
// This land enters tapped unless you control two or more basic lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(PRAIRIE_STREAM, "Prairie Stream")
        .with_subtypes(&["Plains", "Island"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent().with_type(Land).supertype(Basic),
            2,
        )))
}
