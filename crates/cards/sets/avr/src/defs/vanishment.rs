use crate::helpers::*;
use crate::ids::VANISHMENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Vanishment: Put target nonland permanent on top of its owner's library.
// Miracle {U} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(VANISHMENT, "Vanishment", "{4}{U}")
        .with_ability(Ability::miracle("{U}"))
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
}
