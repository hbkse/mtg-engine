use crate::ids::SUNRISE_SOVEREIGN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Sunrise Sovereign: Other Giant creatures you control get +2/+2 and have trample.
pub fn card() -> CardDefinition {
    let giants = || {
        ObjectFilter::creature()
            .subtype("Giant")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        SUNRISE_SOVEREIGN,
        "Sunrise Sovereign",
        "{5}{R}",
        &["Giant", "Warrior"],
        5,
        5,
    )
    .with_ability(Ability::anthem(giants(), 2, 2))
    .with_ability(Ability::grant(giants(), Keyword::Trample))
}
