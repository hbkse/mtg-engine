use crate::ids::ANGEL_OF_FURY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};

// Angel of Fury: Flying
// When this creature dies, you may shuffle it into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_FURY,
        "Angel of Fury",
        "{4}{W}{W}",
        &["Angel"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_dies(Effect::Optional {
            effect: Box::new(Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            }),
        })
        .with_text("When this creature dies, you may shuffle it into its owner's library."),
    )
}
