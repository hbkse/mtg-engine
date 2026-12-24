use crate::helpers::*;
use crate::ids::BELLIGERENT_BRONTODON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Belligerent Brontodon: Each creature you control assigns combat damage equal to its toughness rather than its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLIGERENT_BRONTODON,
        "Belligerent Brontodon",
        "{5}{G}{W}",
        &["Dinosaur"],
        4,
        6,
    )
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: creatures_you_control(),
        },
    ))
}
