use crate::ids::GOBLIN_GAME;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Goblin Game: Each player hides at least one item, then all players reveal them simultaneously. Each player loses life equal to the number of items they revealed. The player who revealed the fewest items then loses half their life, rounded up. If two or more players are tied for fewest, each loses half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOBLIN_GAME, "Goblin Game", "{5}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 608.2d / 101.4: as many items as each player likes, which
            // only they know until all are revealed.
            Effect::secretly_choose_numbers(PlayerRef::EachPlayer, 1),
            Effect::LoseLife {
                player: PlayerRef::EachPlayer,
                amount: Amount::ChosenNumber,
            },
            // Rule 107.1a: rounded up; a negative life total stays as it is
            // (ruling).
            Effect::LoseLife {
                player: PlayerRef::EachPlayer,
                amount: Amount::IfElse {
                    condition: Box::new(revealed_the_fewest()),
                    then: Box::new(Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                        round_up: true,
                    }),
                    otherwise: Box::new(Amount::Fixed(0)),
                },
            },
        ]),
    )
}

/// "That player" revealed the fewest items, alone or tied: their number is
/// the least, compared as negative numbers.
fn revealed_the_fewest() -> Condition {
    let fewest_negated = Amount::GreatestForPlayers {
        players: PlayerRef::EachPlayer,
        amount: Box::new(Amount::Scaled(Box::new(Amount::ChosenNumber), -1)),
    };
    Condition::AmountEquals {
        amount: Amount::Minus(
            Box::new(Amount::Scaled(Box::new(Amount::ChosenNumber), -1)),
            Box::new(fewest_negated),
        ),
        n: 0,
    }
}
