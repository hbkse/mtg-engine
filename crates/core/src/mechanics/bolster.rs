//! Bolster N (rule 701.39): a keyword action built from a choice and
//! +1/+1 counters; nothing in the engine knows about it.
//!
//! 701.39a: "Bolster N" means "Choose a creature with the least toughness
//! among creatures you control. Put N +1/+1 counters on that creature."
//! The creature is chosen as the effect resolves (it isn't targeted), among
//! those tied for the least toughness (`Aggregate::LeastToughness`); with
//! no creature, nothing happens.

use crate::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use crate::object::CounterKind;
use crate::target::ObjectFilter;

impl Effect {
    /// "Bolster N" (rule 701.39a); `count` may be X ("bolster X").
    pub fn bolster(count: Amount) -> Effect {
        let yours = ObjectFilter::creature().you_control();
        let least = Amount::Aggregate {
            over: Objects::Matching(yours.clone()),
            what: Aggregate::LeastToughness,
        };
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, yours.max_toughness_amount(least), 1)
                .named("chosen"),
            Effect::PutCounters {
                on: Objects::named("chosen"),
                counter: CounterKind::PlusOnePlusOne,
                count,
            },
        ])
    }
}
