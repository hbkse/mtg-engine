use crate::ids::UNDYING_BEAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Undying Beast: When this creature dies, put it on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNDYING_BEAST, "Undying Beast", "{3}{B}", &["Beast"], 3, 2)
        .with_ability(
            Ability::when_dies(Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Top,
            })
            .with_text("When this creature dies, put it on top of its owner's library."),
        )
}
