use crate::helpers::*;
use crate::ids::SODDEN_VERDURE;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Sodden Verdure: ({T}: Add {G} or {U}.)
// This land enters tapped unless you control two or more basic lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(SODDEN_VERDURE, "Sodden Verdure")
        .with_subtypes(&["Forest", "Island"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(Supertype::Basic),
            2,
        )))
}
