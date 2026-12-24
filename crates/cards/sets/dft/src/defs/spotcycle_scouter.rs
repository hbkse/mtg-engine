use crate::ids::SPOTCYCLE_SCOUTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spotcycle Scouter: When this Vehicle enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPOTCYCLE_SCOUTER, "Spotcycle Scouter", "{1}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 2)
        .with_ability(
            Ability::when_enters(Effect::scry(2)).with_text("When this Vehicle enters, scry 2."),
        )
        .with_ability(Ability::crew(1))
}
