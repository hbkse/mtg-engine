use crate::helpers::*;
use crate::ids::GRAVEPURGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gravepurge: Put any number of target creature cards from your graveyard on top of your library.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRAVEPURGE, "Gravepurge", "{2}{B}").spell(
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
