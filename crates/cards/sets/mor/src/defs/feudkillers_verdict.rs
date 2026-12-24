use crate::helpers::*;
use crate::ids::FEUDKILLERS_VERDICT;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Feudkiller's Verdict: You gain 10 life. Then if you have more life than an opponent, create a 5/5 white Giant Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FEUDKILLERS_VERDICT, "Feudkiller's Verdict", "{4}{W}{W}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Giant"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_life(10),
                Effect::when(
                    Condition::ForAnyPlayer {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(Amount::LifeOf(PlayerRef::Controller)),
                                Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                            ),
                            n: 1,
                        }),
                    },
                    Effect::create_tokens(token("mor", token_ids::GIANT_WARRIOR_5_5_WHITE), 1),
                ),
            ]),
        )
}
