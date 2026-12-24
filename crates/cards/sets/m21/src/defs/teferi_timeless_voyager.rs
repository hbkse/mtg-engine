use crate::ids::TEFERI_TIMELESS_VOYAGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CantPhaseIn, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teferi, Timeless Voyager: +1: Draw a card.
// −3: Put target creature on top of its owner's library.
// −8: Each creature target opponent controls phases out. Until the end of your next turn, they can't phase in. (Treat them and anything attached to them as though they don't exist.)
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEFERI_TIMELESS_VOYAGER,
        "Teferi, Timeless Voyager",
        "{4}{U}{U}",
        "Teferi",
        4,
    )
    .legendary()
    .with_ability(Ability::loyalty(1, vec![], Effect::draw(1)).with_text("+1: Draw a card."))
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("−3: Put target creature on top of its owner's library."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![TargetSpec::opponent()],
            Effect::PhaseOut {
                what: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                cant_phase_in: Some(CantPhaseIn::UntilEndOfYourNextTurn),
            },
        )
        .with_text("−8: Each creature target opponent controls phases out. Until the end of your next turn, they can't phase in."),
    )
}
