//! Fabricate (rule 702.123): a triggered ability, built from
//! `Trigger::this_enters`, a choice of the two effects (`Effect::ChoiceOf`,
//! made as it resolves) and the Servo token; nothing in the engine knows
//! about it. Each instance is its own triggered ability, so several
//! instances trigger separately (702.123b).
//!
//! Rule 702.123a: "you may put N +1/+1 counters on it. If you don't,
//! create N Servos": a creature no longer on the battlefield gives no
//! choice, only the tokens, and choosing the counters when none can be put
//! (none were) is not putting them, so the tokens are
//! created (Glint-Sleeve Artisan's rulings).

use crate::ability::{Ability, Trigger};
use crate::card::OracleId;
use crate::effect::{Amount, Condition, Effect, Objects};
use crate::object::CounterKind;
use crate::registry;
use crate::target::ObjectFilter;

/// The Servo token's oracle id (`cards::token_ids::SERVO`; the test suite
/// checks they agree). Its definition is with the other tokens, in the
/// cards crate.
pub const SERVO: OracleId = OracleId::from_static("b6ca7bd1-d72e-4260-8b52-997ee1377279");

impl Ability {
    /// Fabricate N (rule 702.123a): "When this permanent enters, you may
    /// put N +1/+1 counters on it. If you don't, create N 1/1 colorless
    /// Servo artifact creature tokens."
    pub fn fabricate(n: u32) -> Ability {
        let servos = || {
            Effect::create_tokens(
                registry::token(&SERVO).expect("the Servo token (a compiled token)"),
                n,
            )
        };
        let counters = Effect::Sequence(vec![
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(n as i32),
            }
            .named("counters"),
            // None put (it can't have them): not putting them.
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::named("counters"),
                    n: 1,
                })),
                servos(),
            ),
        ]);
        let reminder = match n {
            1 => {
                "put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token"
                    .to_string()
            }
            n => {
                let word = super::number_word(n as i32);
                format!(
                    "put {word} +1/+1 counters on it or create {word} 1/1 colorless Servo artifact creature tokens"
                )
            }
        };
        Self::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::if_else(
                // Rule 400.7: still on the battlefield as it resolves.
                Condition::Matches {
                    what: Objects::Matching(ObjectFilter::attached_self()),
                    filter: ObjectFilter::permanent(),
                },
                Effect::ChoiceOf(vec![counters, servos()]),
                servos(),
            ),
        )
        .with_text(&format!(
            "Fabricate {n} (When this creature enters, {reminder}.)"
        ))
    }
}
