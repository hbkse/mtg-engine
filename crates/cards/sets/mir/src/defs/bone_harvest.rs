use crate::helpers::*;
use crate::ids::BONE_HARVEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Bone Harvest: Put any number of target creature cards from your graveyard on top of your library.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BONE_HARVEST, "Bone Harvest", "{2}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).any_number()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::EachTarget,
                position: LibraryPosition::TopArrangedByOwner,
            },
            draw_next_upkeep(),
        ]),
    )
}
