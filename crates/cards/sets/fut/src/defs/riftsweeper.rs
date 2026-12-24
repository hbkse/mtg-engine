use crate::ids::RIFTSWEEPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Riftsweeper: When this creature enters, choose target face-up exiled card. Its owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIFTSWEEPER,
        "Riftsweeper",
        "{1}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_exile().face_down(false),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("When this creature enters, choose target face-up exiled card. Its owner shuffles it into their library."),
    )
}
