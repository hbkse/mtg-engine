use crate::ids::HUNTING_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hunting Drake: Flying
// When this creature enters, put target red or green creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNTING_DRAKE, "Hunting Drake", "{4}{U}", &["Drake"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .color(Color::Red)
                        .color(Color::Green),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            )
            .with_text("When this creature enters, put target red or green creature on top of its owner's library."),
        )
}
