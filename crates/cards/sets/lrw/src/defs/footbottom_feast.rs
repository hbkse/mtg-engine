use crate::ids::FOOTBOTTOM_FEAST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Footbottom Feast: Put any number of target creature cards from your graveyard on top of your library.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOOTBOTTOM_FEAST, "Footbottom Feast", "{2}{B}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_control(),
            )
            .any_number(),
        ],
        Effect::seq(vec![
            // Rule 401.4: their owner (you) arranges them.
            Effect::PutIntoLibrary {
                what: Objects::EachTarget,
                position: LibraryPosition::TopArrangedByOwner,
            },
            Effect::draw(1),
        ]),
    )
}
