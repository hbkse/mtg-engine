use crate::ids::DIMINISHING_RETURNS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Diminishing Returns: Each player shuffles their hand and graveyard into their library. You exile the top ten cards of your library. Then each player draws up to seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIMINISHING_RETURNS, "Diminishing Returns", "{2}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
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
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(10)),
            }),
            // Rules 121.1 / 608.2d: each player chooses how many, up to
            // seven, and draws that many.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseNumber {
                            min: 0,
                            max: Some(Amount::Fixed(7)),
                        },
                        Effect::DrawCards {
                            player: PlayerRef::ThatPlayer,
                            count: Amount::ChosenNumber,
                        },
                    ])),
                }),
            },
        ]),
    )
}
