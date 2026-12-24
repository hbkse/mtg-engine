use crate::ids::FINALE_OF_REVELATION;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Finale of Revelation: Draw X cards. If X is 10 or more, instead shuffle your graveyard into your library, draw X cards, untap up to five lands, and you have no maximum hand size for the rest of the game. Exile Finale of Revelation.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FINALE_OF_REVELATION, "Finale of Revelation", "{X}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 10,
                },
                Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                        position: LibraryPosition::Shuffled,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::X,
                    },
                    Effect::UntapUpTo {
                        filter: ObjectFilter::permanent().with_type(Land),
                        max: 5,
                    },
                    Effect::no_maximum_hand_size_for_the_rest_of_the_game(),
                ]),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
