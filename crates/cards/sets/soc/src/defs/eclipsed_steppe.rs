use crate::helpers::*;
use crate::ids::ECLIPSED_STEPPE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Eclipsed Steppe: ({T}: Add {W} or {B}.)
// This land enters tapped unless you control two or more basic lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(ECLIPSED_STEPPE, "Eclipsed Steppe")
        .with_subtypes(&["Plains", "Swamp"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(mtg_engine_core::card::Supertype::Basic),
            2,
        )))
}
