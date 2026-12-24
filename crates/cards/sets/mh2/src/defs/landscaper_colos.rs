use crate::ids::LANDSCAPER_COLOS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Landscaper Colos: When this creature enters, put target card from an opponent's graveyard on the bottom of their library.
// Basic landcycling {1}{W} ({1}{W}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LANDSCAPER_COLOS,
        "Landscaper Colos",
        "{5}{W}",
        &["Goat", "Beast"],
        4,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("When this creature enters, put target card from an opponent's graveyard on the bottom of their library."),
    )
    .with_ability(Ability::typecycling("Basic land", "{1}{W}"))
}
