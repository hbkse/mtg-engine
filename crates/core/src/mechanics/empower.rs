//! Empower (keyword action 701.71): "empower Jace N" creates a Jace
//! planeswalker token if you control none, then puts loyalty counters on
//! one you choose; a sequence of existing effects.

use crate::card::OracleId;
use crate::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use crate::object::CounterKind;
use crate::registry;
use crate::target::ObjectFilter;

/// The Jace token's oracle id (`cards::token_ids::JACE`; the test suite
/// checks they agree). Its definition is with the other tokens, in the
/// cards crate.
pub const JACE: OracleId = OracleId::from_static("a6a09b69-dd86-4fda-8971-b77a2a4abddb");

impl Effect {
    /// Empower Jace N (rules 701.71 / 701.71a): "If you don't control a Jace
    /// planeswalker token, create a blue Jace planeswalker token with 0
    /// loyalty, '[−1]: Surveil 1,' and '[−3]: Draw a card.' Choose a Jace
    /// planeswalker token you control. Put N loyalty counters on it."
    pub fn empower_jace(n: u32) -> Effect {
        use crate::card::CardType::Planeswalker;
        let jace_tokens = ObjectFilter::permanent()
            .with_type(Planeswalker)
            .subtype("Jace")
            .token(true)
            .you_control();
        // The token rule 701.71a describes: Scryfall's Jace token.
        let jace = registry::token(&JACE).expect("the Jace token (a compiled token)");
        Effect::seq(vec![
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(jace_tokens.clone()),
                        what: Aggregate::Count,
                    },
                    n: 1,
                })),
                Effect::create_tokens(jace, 1),
            ),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: jace_tokens,
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutCounters {
                on: Objects::named("chosen"),
                counter: CounterKind::Loyalty,
                count: Amount::Fixed(n as i32),
            },
        ])
    }

    /// Empower Jace X with X computed as the effect resolves ("empower Jace
    /// X, where X is the number of creatures you control"): `empower_jace`
    /// with that many loyalty counters (rule 701.71a).
    pub fn empower_jace_by(n: Amount) -> Effect {
        let Effect::Sequence(mut steps) = Effect::empower_jace(0) else {
            unreachable!("empower_jace is a sequence")
        };
        if let Some(Effect::PutCounters { count, .. }) = steps.last_mut() {
            *count = n;
        }
        Effect::Sequence(steps)
    }
}
