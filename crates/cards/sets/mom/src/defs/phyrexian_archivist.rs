use crate::helpers::*;
use crate::ids::PHYREXIAN_ARCHIVIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phyrexian Archivist: Reach
// {2}, {T}: Put target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_ARCHIVIST,
        "Phyrexian Archivist",
        "{6}",
        &["Phyrexian", "Construct"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Reach])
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
