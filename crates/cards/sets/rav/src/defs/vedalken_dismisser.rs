use crate::ids::VEDALKEN_DISMISSER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Vedalken Dismisser: When this creature enters, put target creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_DISMISSER,
        "Vedalken Dismisser",
        "{5}{U}",
        &["Vedalken", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("When this creature enters, put target creature on top of its owner's library."),
    )
}
