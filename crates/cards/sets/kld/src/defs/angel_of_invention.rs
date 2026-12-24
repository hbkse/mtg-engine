use crate::helpers::*;
use crate::ids::ANGEL_OF_INVENTION;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Lifelink, Vigilance},
};
use mtg_engine_core::card::CardDefinition;

// Angel of Invention: Flying, vigilance, lifelink
// Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless Servo artifact creature tokens.)
// Other creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_INVENTION,
        "Angel of Invention",
        "{3}{W}{W}",
        &["Angel"],
        2,
        1,
    )
    .with_keywords(&[Flying, Vigilance, Lifelink])
    .with_ability(Ability::fabricate(2))
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
}
