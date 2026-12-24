use crate::ids::BRUTALIZER_EXARCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brutalizer Exarch: When this creature enters, choose one —
// • Search your library for a creature card, reveal it, then shuffle and put that card on top.
// • Put target noncreature permanent on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRUTALIZER_EXARCH,
        "Brutalizer Exarch",
        "{5}{G}",
        &["Phyrexian", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::search_library(
                        ObjectFilter::card_in_library().with_type(CardType::Creature),
                        1,
                        CardDestination::TopOfLibrary,
                    ),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().not_type(CardType::Creature),
                    )],
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Bottom,
                    },
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Search your library for a creature card, reveal it, then shuffle and put that card on top.\n• Put target noncreature permanent on the bottom of its owner's library."),
    )
}
