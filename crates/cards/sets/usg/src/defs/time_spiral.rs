use crate::helpers::*;
use crate::ids::TIME_SPIRAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Time Spiral: Exile Time Spiral. Each player shuffles their hand and graveyard into their library, then draws seven cards. You untap up to six lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIME_SPIRAL, "Time Spiral", "{4}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::This),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
                    ])),
                    position: LibraryPosition::Shuffled,
                }),
            },
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(7),
            },
            Effect::UntapUpTo {
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                max: 6,
            },
        ]),
    )
}
