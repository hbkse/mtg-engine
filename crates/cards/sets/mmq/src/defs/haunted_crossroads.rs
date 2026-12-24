use crate::helpers::*;
use crate::ids::HAUNTED_CROSSROADS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Haunted Crossroads: {B}: Put target creature card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HAUNTED_CROSSROADS, "Haunted Crossroads", "{2}{B}").with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("{B}: Put target creature card from your graveyard on top of your library."),
    )
}
