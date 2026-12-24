use crate::ids::PEEMA_OUTRIDER;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;

// Peema Outrider: Trample
// Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEEMA_OUTRIDER,
        "Peema Outrider",
        "{2}{G}{G}",
        &["Elf", "Artificer"],
        3,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::fabricate(1))
}
