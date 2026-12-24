use crate::helpers::*;
use crate::ids::GIFT_OF_ESTATES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gift of Estates: If an opponent controls more lands than you, search your library for up to three Plains cards, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let lands = ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::sorcery(GIFT_OF_ESTATES, "Gift of Estates", "{1}{W}").spell(
        vec![],
        Effect::when(
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(lands.clone().controlled_by_that_player())),
                        Box::new(count(lands.you_control())),
                    ),
                    n: 1,
                }),
            },
            // Rule 701.23a: a search, then a shuffle.
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().subtype("Plains"),
                max: Amount::Fixed(3),
                together: vec![],
                destination: CardDestination::Hand,
            },
        ),
    )
}
