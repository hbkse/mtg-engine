use crate::ids::TRUE_NAME_NEMESIS;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// True-Name Nemesis: As this creature enters, choose a player.
// This creature has protection from the chosen player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUE_NAME_NEMESIS,
        "True-Name Nemesis",
        "{1}{U}{U}",
        &["Merfolk", "Rogue"],
        3,
        1,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Player))
    // Rule 702.16k: each object the player controls, and each they own that
    // nobody else controls.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).controlled_by(ControllerFilter::ChosenPlayer),
    ))
}
