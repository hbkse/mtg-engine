use crate::helpers::*;
use crate::ids::KEEPER_OF_THE_CADENCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keeper of the Cadence: {3}: Put target artifact, instant, or sorcery card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KEEPER_OF_THE_CADENCE, "Keeper of the Cadence", "{4}{U}", &["Human", "Wizard"], 2, 5)
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().any_type(&[
                        CardType::Artifact,
                        CardType::Instant,
                        CardType::Sorcery,
                    ]),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("{3}: Put target artifact, instant, or sorcery card from a graveyard on the bottom of its owner's library."),
        )
}
