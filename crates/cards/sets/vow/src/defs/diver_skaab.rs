use crate::ids::DIVER_SKAAB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Diver Skaab: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, target creature's owner puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIVER_SKAAB, "Diver Skaab", "{3}{U}{U}", &["Zombie"], 3, 5)
        .with_ability(Ability::exploit())
        .with_ability(
            Ability::triggered(
                Trigger::exploits(ObjectFilter::creature()),
                vec![TargetSpec::creature()],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::OwnerChooses,
                },
            )
            .with_text("When this creature exploits a creature, target creature's owner puts it on their choice of the top or bottom of their library."),
        )
}
