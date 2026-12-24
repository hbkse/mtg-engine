use crate::helpers::*;
use crate::ids::JADE_CAST_SENTINEL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jade-Cast Sentinel: Reach
// {2}, {T}: Put target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADE_CAST_SENTINEL,
        "Jade-Cast Sentinel",
        "{4}",
        &["Ape", "Snake"],
        1,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text(
            "{2}, {T}: Put target card from a graveyard on the bottom of its owner's library.",
        ),
    )
}
