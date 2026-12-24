use crate::helpers::*;
use crate::ids::TIMELY_REINFORCEMENTS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Timely Reinforcements: If you have less life than an opponent, you gain 6 life. If you control fewer creatures than an opponent, create three 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    let opponent_has_more = |theirs: Amount, yours: Amount| Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(Box::new(theirs), Box::new(yours)),
            n: 1,
        }),
    };
    CardDefinition::sorcery(TIMELY_REINFORCEMENTS, "Timely Reinforcements", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                opponent_has_more(
                    Amount::LifeOf(PlayerRef::ThatPlayer),
                    Amount::LifeOf(PlayerRef::Controller),
                ),
                Effect::gain_life(6),
            ),
            Effect::when(
                opponent_has_more(
                    count(ObjectFilter::creature().controlled_by_that_player()),
                    count(creatures_you_control()),
                ),
                Effect::create_tokens(token("m12", token_ids::SOLDIER_1_1_WHITE), 3),
            ),
        ]),
    )
}
