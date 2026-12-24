use crate::ids::FRANTIC_SALVAGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Frantic Salvage: Put any number of target artifact cards from your graveyard on top of your library.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRANTIC_SALVAGE, "Frantic Salvage", "{3}{W}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact),
            )
            .any_number(),
        ],
        Effect::seq(vec![
            // Rule 401.4: the player puts them on top in the order they choose.
            Effect::PutIntoLibrary {
                what: Objects::EachTarget,
                position: LibraryPosition::TopInAnyOrder,
            },
            Effect::draw(1),
        ]),
    )
}
