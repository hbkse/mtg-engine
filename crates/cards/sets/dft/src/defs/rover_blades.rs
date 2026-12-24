use crate::ids::ROVER_BLADES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rover Blades: Double strike
// Equipped creature has double strike.
// Equip {4}
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn. Creatures can't be attached to other permanents.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ROVER_BLADES, "Rover Blades", "{3}")
        .with_subtypes(&["Equipment", "Vehicle"])
        .with_pt(2, 2)
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::DoubleStrike,
        ))
        .with_ability(Ability::equip("{4}"))
        .with_ability(Ability::crew(2))
}
