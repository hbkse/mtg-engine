use crate::helpers::*;
use crate::ids::BEZA_THE_BOUNDING_SPRING;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Beza, the Bounding Spring: When Beza enters, create a Treasure token if an opponent controls more lands than you. You gain 4 life if an opponent has more life than you. Create two 1/1 blue Fish creature tokens if an opponent controls more creatures than you. Draw a card if an opponent has more cards in hand than you.
pub fn card() -> CardDefinition {
    // "If an opponent has more [amount] than you."
    let opponent_has_more = |theirs: Amount, yours: Amount| Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(Box::new(theirs), Box::new(yours)),
            n: 1,
        }),
    };
    let lands = ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        BEZA_THE_BOUNDING_SPRING,
        "Beza, the Bounding Spring",
        "{2}{W}{W}",
        &["Elemental", "Elk"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::when(
                opponent_has_more(
                    count(lands.clone().controlled_by_that_player()),
                    count(lands.you_control()),
                ),
                Effect::create_tokens(token("blb", token_ids::TREASURE), 1),
            ),
            Effect::when(
                opponent_has_more(
                    Amount::LifeOf(PlayerRef::ThatPlayer),
                    Amount::LifeOf(PlayerRef::Controller),
                ),
                Effect::gain_life(4),
            ),
            Effect::when(
                opponent_has_more(
                    count(ObjectFilter::creature().controlled_by_that_player()),
                    count(creatures_you_control()),
                ),
                Effect::create_tokens(token("blb", token_ids::FISH_1_1_BLUE), 2),
            ),
            Effect::when(
                opponent_has_more(
                    count(ObjectFilter::card_in_hand().controlled_by_that_player()),
                    count(ObjectFilter::card_in_hand().you_control()),
                ),
                Effect::draw(1),
            ),
        ]))
        .with_text("When Beza enters, create a Treasure token if an opponent controls more lands than you. You gain 4 life if an opponent has more life than you. Create two 1/1 blue Fish creature tokens if an opponent controls more creatures than you. Draw a card if an opponent has more cards in hand than you."),
    )
}
