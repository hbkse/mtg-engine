use crate::helpers::*;
use crate::ids::ORESKOS_EXPLORER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Oreskos Explorer: When this creature enters, search your library for up to X Plains cards, where X is the number of players who control more lands than you. Reveal those cards, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(ORESKOS_EXPLORER, "Oreskos Explorer", "{1}{W}", &["Cat", "Scout"], 2, 2).with_ability(
        Ability::when_enters(Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library().subtype("Plains"),
            max: Amount::CountPlayers {
                players: PlayerRef::EachPlayer,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(lands().controlled_by_that_player())),
                        Box::new(count(lands().you_control())),
                    ),
                    n: 1,
                }),
            },
            together: vec![],
            destination: CardDestination::Hand,
        })
        .with_text("When this creature enters, search your library for up to X Plains cards, where X is the number of players who control more lands than you. Reveal those cards, put them into your hand, then shuffle."),
    )
}
