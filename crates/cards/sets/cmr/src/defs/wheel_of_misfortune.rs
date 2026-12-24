use crate::ids::WHEEL_OF_MISFORTUNE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};

// Wheel of Misfortune: Each player secretly chooses a number 0 or greater, then all players reveal those numbers simultaneously and determine the highest and lowest numbers revealed this way. Wheel of Misfortune deals damage equal to the highest number to each player who chose that number. Each player who didn't choose the lowest number discards their hand, then draws seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WHEEL_OF_MISFORTUNE, "Wheel of Misfortune", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::secretly_choose_numbers(PlayerRef::EachPlayer, 0),
            // Rule 120.4: one instruction, so whoever chose it is dealt the
            // damage at the same time.
            Effect::damage_at_once(
                Objects::This,
                [PlayerRef::Controller, PlayerRef::EachOpponent]
                    .map(|p| (DamageTo::Players(p), highest_if_chosen_by(p)))
                    .to_vec(),
            ),
            // Two players: at most one of them didn't choose the lowest.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::Not(Box::new(equal(Amount::ChosenNumber, lowest()))),
                    Effect::seq(vec![
                        Effect::Discard {
                            player: PlayerRef::ThatPlayer,
                            count: None,
                        },
                        Effect::DrawCards {
                            player: PlayerRef::ThatPlayer,
                            count: Amount::Fixed(7),
                        },
                    ]),
                )),
            },
        ]),
    )
}

/// The highest number any of these players chose.
fn highest(players: PlayerRef) -> Amount {
    Amount::GreatestForPlayers {
        players,
        amount: Box::new(Amount::ChosenNumber),
    }
}

fn equal(a: Amount, b: Amount) -> Condition {
    Condition::AmountEquals {
        amount: Amount::Minus(Box::new(a), Box::new(b)),
        n: 0,
    }
}

/// The highest number for the player who chose it, 0 for one who didn't.
fn highest_if_chosen_by(player: PlayerRef) -> Amount {
    Amount::IfElse {
        condition: Box::new(equal(highest(player), highest(PlayerRef::EachPlayer))),
        then: Box::new(highest(player)),
        otherwise: Box::new(Amount::Fixed(0)),
    }
}

/// The lowest number: the greatest of their negatives, negated.
fn lowest() -> Amount {
    Amount::Scaled(
        Box::new(Amount::GreatestForPlayers {
            players: PlayerRef::EachPlayer,
            amount: Box::new(Amount::Scaled(Box::new(Amount::ChosenNumber), -1)),
        }),
        -1,
    )
}
