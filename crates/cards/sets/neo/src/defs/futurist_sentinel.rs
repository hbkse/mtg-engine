use crate::ids::FUTURIST_SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Futurist Sentinel: Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FUTURIST_SENTINEL, "Futurist Sentinel", "{3}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_ability(Ability::crew(3))
}
