use crate::helpers::*;
use crate::ids::SUNSET_REVELRY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sunset Revelry: If an opponent has more life than you, you gain 4 life.
// If an opponent controls more creatures than you, create two 1/1 white Human creature tokens.
// If an opponent has more cards in hand than you, draw a card.
pub fn card() -> CardDefinition {
    // "If an opponent has more [amount] than you."
    let opponent_has_more = |theirs: Amount, yours: Amount| Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(Box::new(theirs), Box::new(yours)),
            n: 1,
        }),
    };
    CardDefinition::sorcery(SUNSET_REVELRY, "Sunset Revelry", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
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
                Effect::create_tokens(token("mid", token_ids::HUMAN_1_1_WHITE), 2),
            ),
            Effect::when(
                opponent_has_more(
                    count(ObjectFilter::card_in_hand().controlled_by_that_player()),
                    count(ObjectFilter::card_in_hand().you_control()),
                ),
                Effect::draw(1),
            ),
        ]),
    )
}
