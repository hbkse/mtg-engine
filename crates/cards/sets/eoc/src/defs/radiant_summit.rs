use crate::helpers::*;
use crate::ids::RADIANT_SUMMIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Radiant Summit: ({T}: Add {R} or {W}.)
// This land enters tapped unless you control two or more basic lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(RADIANT_SUMMIT, "Radiant Summit")
        .with_subtypes(&["Mountain", "Plains"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(Supertype::Basic),
            2,
        )))
}
