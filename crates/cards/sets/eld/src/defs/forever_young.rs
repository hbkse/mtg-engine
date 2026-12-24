use crate::helpers::*;
use crate::ids::FOREVER_YOUNG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Forever Young: Put any number of target creature cards from your graveyard on top of your library. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FOREVER_YOUNG, "Forever Young", "{1}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).any_number()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::EachTarget,
                position: LibraryPosition::TopArrangedByOwner,
            },
            Effect::draw(1),
        ]),
    )
}
