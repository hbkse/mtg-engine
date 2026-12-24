use crate::helpers::*;
use crate::ids::SCORCHED_GEYSER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Scorched Geyser: ({T}: Add {U} or {R}.)
// This land enters tapped unless you control two or more basic lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(SCORCHED_GEYSER, "Scorched Geyser")
        .with_subtypes(&["Island", "Mountain"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(mtg_engine_core::card::Supertype::Basic),
            2,
        )))
}
