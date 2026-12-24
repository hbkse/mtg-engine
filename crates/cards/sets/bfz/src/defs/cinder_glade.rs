use crate::helpers::*;
use crate::ids::CINDER_GLADE;
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::target::ObjectFilter;

// Cinder Glade: ({T}: Add {R} or {G}.)
// This land enters tapped unless you control two or more basic lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(CINDER_GLADE, "Cinder Glade")
        .with_subtypes(&["Mountain", "Forest"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent().with_type(Land).supertype(Basic),
            2,
        )))
}
