use crate::helpers::*;
use crate::ids::OBLATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Oblation: The owner of target nonland permanent shuffles it into their library, then draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OBLATION, "Oblation", "{2}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Shuffled,
            },
            Effect::DrawCards {
                player: PlayerRef::OwnerOfTarget(0),
                count: Amount::Fixed(2),
            },
        ]),
    )
}
