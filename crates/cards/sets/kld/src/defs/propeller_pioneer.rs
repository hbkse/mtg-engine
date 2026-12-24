use crate::ids::PROPELLER_PIONEER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Propeller Pioneer: Flying
// Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROPELLER_PIONEER,
        "Propeller Pioneer",
        "{3}{W}",
        &["Human", "Artificer"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::fabricate(1))
}
