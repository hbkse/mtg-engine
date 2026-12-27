use crate::ids::ETHER_WELL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ether Well: Put target creature on top of its owner's library. If that creature is red, you may put it on the bottom of its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ETHER_WELL, "Ether Well", "{3}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().color(Color::Red),
            },
            Effect::ChoiceOf(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                }
                .worded("Top of its owner's library"),
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                }
                .worded("Bottom of its owner's library"),
            ]),
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        ),
    )
}
