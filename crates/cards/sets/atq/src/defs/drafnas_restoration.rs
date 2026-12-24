use crate::ids::DRAFNAS_RESTORATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drafna's Restoration: Put any number of target artifact cards from target player's graveyard on top of their library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRAFNAS_RESTORATION, "Drafna's Restoration", "{U}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .controlled_by_target(0),
            )
            .any_number(),
        ],
        Effect::PutIntoLibrary {
            what: Objects::EachTarget,
            position: LibraryPosition::TopInAnyOrder,
        },
    )
}
