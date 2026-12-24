use crate::helpers::*;
use crate::ids::DAIN_LORD_OF_THE_IRON_HILLS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Dáin, Lord of the Iron Hills: Vigilance
// Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring story for the rest of the game.)
// As long as you have an enduring story, creatures can't attack you unless their controller pays {1} for each of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAIN_LORD_OF_THE_IRON_HILLS,
        "Dáin, Lord of the Iron Hills",
        "{1}{W}",
        &["Dwarf", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(Ability::storied())
    .with_ability(Ability::as_long_as(
        Condition::YouHaveEnduringStory,
        StaticAbility::cost_to_attack(ObjectFilter::creature(), Who::You, cost("{1}")),
    ))
}
