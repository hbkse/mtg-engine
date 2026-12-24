use crate::helpers::*;
use crate::ids::SAMUT_HAZORETS_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Samut, Hazoret's Champion: Creatures you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMUT_HAZORETS_CHAMPION,
        "Samut, Hazoret's Champion",
        "{1}{R}",
        &["Human", "Warrior", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::grant(creatures_you_control(), Haste))
}
