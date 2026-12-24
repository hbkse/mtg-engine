use crate::ids::BEACON_OF_UNREST;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Beacon of Unrest: Put target artifact or creature card from a graveyard onto the battlefield under your control. Shuffle Beacon of Unrest into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BEACON_OF_UNREST, "Beacon of Unrest", "{3}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().any_type(&[Artifact, Creature]),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
