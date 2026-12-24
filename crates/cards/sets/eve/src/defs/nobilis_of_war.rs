use crate::helpers::*;
use crate::ids::NOBILIS_OF_WAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Nobilis of War: Flying
// Attacking creatures you control get +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOBILIS_OF_WAR,
        "Nobilis of War",
        "{R/W}{R/W}{R/W}{R/W}{R/W}",
        &["Spirit", "Avatar"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(creatures_you_control().attacking(), 2, 0))
}
