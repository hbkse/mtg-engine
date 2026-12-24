use crate::ids::PSYCHIC_TRANSFER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Psychic Transfer: If the difference between your life total and target player's life total is 5 or less, exchange life totals with that player.
pub fn card() -> CardDefinition {
    let gap_at_least_six = |a: PlayerRef, b: PlayerRef| Condition::AmountAtLeast {
        amount: Amount::Minus(Box::new(Amount::LifeOf(a)), Box::new(Amount::LifeOf(b))),
        n: 6,
    };
    CardDefinition::sorcery(PSYCHIC_TRANSFER, "Psychic Transfer", "{4}{U}").spell(
        vec![TargetSpec::player()],
        Effect::If {
            condition: Condition::All(vec![
                Condition::Not(Box::new(gap_at_least_six(
                    PlayerRef::Controller,
                    PlayerRef::Target(0),
                ))),
                Condition::Not(Box::new(gap_at_least_six(
                    PlayerRef::Target(0),
                    PlayerRef::Controller,
                ))),
            ]),
            // Rule 701.12c.
            then: Box::new(Effect::ExchangeLifeTotals {
                a: PlayerRef::Controller,
                b: PlayerRef::Target(0),
            }),
            otherwise: None,
        },
    )
}
