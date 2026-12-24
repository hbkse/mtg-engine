use crate::helpers::*;
use crate::ids::COGWORK_ARCHIVIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cogwork Archivist: Reach
// {2}, {T}: Put target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COGWORK_ARCHIVIST, "Cogwork Archivist", "{6}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Construct"])
        .with_pt(4, 5)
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
