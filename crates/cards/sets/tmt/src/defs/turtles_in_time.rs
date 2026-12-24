use crate::ids::TURTLES_IN_TIME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Turtles in Time: Return all creatures to their owners' hands. Each player may shuffle their hand and graveyard into their library, then each player who does draws seven cards.
// Exile Turtles in Time.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TURTLES_IN_TIME, "Turtles in Time", "{5}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature())),
            Effect::EachPlayerMay {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachWhoDoes,
                        effect: Box::new(Effect::PutIntoLibrary {
                            what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(
                                vec![
                                    ObjectFilter::card_in_hand().controlled_by_that_player(),
                                    ObjectFilter::card_in_graveyard().controlled_by_that_player(),
                                ],
                            )),
                            position: LibraryPosition::Shuffled,
                        }),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::EachWhoDoes,
                        count: Amount::Fixed(7),
                    },
                ])),
            },
            Effect::exile(Objects::This),
        ]),
    )
}
