use crate::ids::DAYS_UNDOING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Day's Undoing: Each player shuffles their hand and graveyard into their library, then draws seven cards. If it's your turn, end the turn. (Exile all spells and abilities from the stack, including this card. Discard down to your maximum hand size. Damage wears off, and "this turn" and "until end of turn" effects end.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAYS_UNDOING, "Day's Undoing", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::card_in_hand().controlled_by_that_player(),
                        ObjectFilter::card_in_graveyard().controlled_by_that_player(),
                    ])),
                    position: LibraryPosition::Shuffled,
                }),
            },
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(7),
            },
            // Rule 725.1.
            Effect::when(Condition::YourTurn, Effect::EndTheTurn),
        ]),
    )
}
