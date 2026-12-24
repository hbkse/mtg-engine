use crate::ids::IRONTREAD_CRUSHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Irontread Crusher: Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IRONTREAD_CRUSHER, "Irontread Crusher", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_ability(Ability::crew(3))
}
