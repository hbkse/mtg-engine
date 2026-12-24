use crate::helpers::*;
use crate::ids::TOMB_TRAWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tomb Trawler: {2}: Put target card from your graveyard on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOMB_TRAWLER, "Tomb Trawler", "{2}", &["Golem"], 0, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_control(),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("{2}: Put target card from your graveyard on the bottom of your library."),
        )
}
