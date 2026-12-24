use crate::helpers::*;
use crate::ids::BARKFORM_HARVESTER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barkform Harvester: Changeling (This card is every creature type.)
// Reach
// {2}: Put target card from your graveyard on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARKFORM_HARVESTER,
        "Barkform Harvester",
        "{3}",
        &["Shapeshifter"],
        2,
        3,
    )
    .also_type(Artifact)
    .with_keywords(&[Changeling, Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own(),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{2}: Put target card from your graveyard on the bottom of your library."),
    )
}
