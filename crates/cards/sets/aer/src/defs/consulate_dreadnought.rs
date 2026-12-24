use crate::ids::CONSULATE_DREADNOUGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Consulate Dreadnought: Crew 6 (Tap any number of creatures you control with total power 6 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONSULATE_DREADNOUGHT, "Consulate Dreadnought", "{1}")
        .with_subtypes(&["Vehicle"])
        .with_pt(7, 11)
        .with_ability(Ability::crew(6))
}
