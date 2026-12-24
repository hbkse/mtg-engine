use crate::helpers::*;
use crate::ids::EVEN_THE_ODDS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Even the Odds: Cast this spell only if you control fewer creatures than each opponent.
// Create three 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    // Every opponent controls more creatures: no opponent controls as many
    // or fewer.
    let fewer_than_each = Condition::Not(Box::new(Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(count(ObjectFilter::creature().controlled_by_that_player())),
                Box::new(count(creatures_you_control())),
            ),
            n: 1,
        }))),
    }));
    CardDefinition::instant(EVEN_THE_ODDS, "Even the Odds", "{2}{W}")
        .with_ability(Ability::CastOnly(fewer_than_each))
        .spell(
            vec![],
            Effect::create_tokens(token("fut", token_ids::SOLDIER_1_1_WHITE), 3),
        )
}
