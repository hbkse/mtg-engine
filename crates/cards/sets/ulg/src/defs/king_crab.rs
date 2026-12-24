use crate::helpers::*;
use crate::ids::KING_CRAB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// King Crab: {1}{U}, {T}: Put target green creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KING_CRAB, "King Crab", "{4}{U}{U}", &["Crab"], 4, 5).with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Green),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("{1}{U}, {T}: Put target green creature on top of its owner's library."),
    )
}
