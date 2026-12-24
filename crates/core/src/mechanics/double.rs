//! Double (keyword action 701.10): doubling power and life totals, as a
//! pump of each creature's own current values (`Objects::Affected` in
//! `Effect::Pump`) or a life gain (or, below 0, loss) of the current value.
//! Tripling (701.11, 701.11a-c) is the same pump with twice those values.

use crate::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};

impl Effect {
    /// "Double the power of [these creatures] until end of turn" (rules
    /// 701.10a-c): each gets +X/+0 where X is its power as this resolves
    /// (a negative X lowers it further, 701.10c). Each creature's X is its
    /// own (`Objects::Affected`).
    pub fn double_power(what: Objects) -> Effect {
        Effect::Pump {
            what,
            power: Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::Power,
            },
            toughness: Amount::Fixed(0),
        }
    }

    /// "Double the power and toughness of [these creatures] until end of
    /// turn" (rules 701.10a-b): each gets +X/+Y where X is its power and Y
    /// its toughness as this resolves (608.2h), each its own.
    pub fn double_power_toughness(what: Objects) -> Effect {
        Effect::Pump {
            what,
            power: Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::Power,
            },
            toughness: Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::Toughness,
            },
        }
    }

    /// "Double [player]'s life total" (rule 701.10d): they gain or lose
    /// the life that makes their total twice its current value: a positive
    /// total gains life equal to it, a negative one loses life equal to its
    /// absolute value (-10 becomes -20), 0 stays 0.
    pub fn double_life(player: PlayerRef) -> Effect {
        Effect::If {
            condition: Condition::AmountAtLeast {
                amount: Amount::LifeOf(player),
                n: 0,
            },
            then: Box::new(Effect::GainLife {
                player,
                amount: Amount::LifeOf(player),
            }),
            otherwise: Some(Box::new(Effect::LoseLife {
                player,
                amount: Amount::Minus(Box::new(Amount::Fixed(0)), Box::new(Amount::LifeOf(player))),
            })),
        }
    }
}
