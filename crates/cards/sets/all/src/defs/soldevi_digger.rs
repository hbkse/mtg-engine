use crate::helpers::*;
use crate::ids::SOLDEVI_DIGGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Soldevi Digger: {2}: Put the top card of your graveyard on the bottom of your library.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::card_in_graveyard().you_own();
    CardDefinition::artifact(SOLDEVI_DIGGER, "Soldevi Digger", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::Matching(yours().top_of_graveyard_among(yours())),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{2}: Put the top card of your graveyard on the bottom of your library."),
    )
}
