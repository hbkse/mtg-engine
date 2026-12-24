use crate::helpers::*;
use crate::ids::CYBERNETIC_SPECIALIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cybernetic Specialist: When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {1}, {T}: Put target card from your graveyard on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYBERNETIC_SPECIALIST,
        "Cybernetic Specialist",
        "{2}",
        &["Human", "Scientist"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text(
            "When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{1}, {T}: Put target card from your graveyard on the bottom of your library."),
    )
}
