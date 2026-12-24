use crate::helpers::*;
use crate::ids::PARADOX_SHAPER_OMIT_VARIABLES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Paradox Shaper: At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared. {2}: Put target card from your graveyard on the bottom of your library.
// // Omit Variables: Mill three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARADOX_SHAPER_OMIT_VARIABLES,
        "Paradox Shaper",
        "{1}{U/B}",
        &["Octopus", "Wizard"],
        1,
        3,
    )
    .with_ability(upkeep_prepare(
        "At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared.",
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{2}"))],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_control(),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{2}: Put target card from your graveyard on the bottom of your library."),
    )
    .with_prepare_spell(omit_variables(PARADOX_SHAPER_OMIT_VARIABLES))
}
