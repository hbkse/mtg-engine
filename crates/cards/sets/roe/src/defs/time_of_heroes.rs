use crate::helpers::*;
use crate::ids::TIME_OF_HEROES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mechanics::level_up::level;

// Time of Heroes: Each creature you control with a level counter on it gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TIME_OF_HEROES, "Time of Heroes", "{1}{W}").with_ability(
        Ability::anthem(creatures_you_control().with_counter(level()), 2, 2),
    )
}
