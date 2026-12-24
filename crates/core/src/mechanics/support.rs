//! Support N (rule 701.41): a keyword action built from targets and
//! +1/+1 counters; nothing in the engine knows about it.
//!
//! 701.41a: "Support N" on a permanent means "Put a +1/+1 counter on each
//! of up to N other target creatures"; on an instant or sorcery spell, "on
//! each of up to N target creatures". The "up to N target creatures" are N
//! optional specs forming one instance of the word "target" (rule 115.3:
//! they must be different creatures), so any targets the card names after
//! them start at index N (written with `TargetSpec::separate_word`), and
//! the counters go only on these N, never on the later targets.

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, Objects};
use crate::object::CounterKind;
use crate::target::{ObjectFilter, TargetSpec};

impl TargetSpec {
    /// The targets of "support N" (rule 701.41a): up to N target creatures,
    /// "other" ones when `other` (support on a permanent). They come first,
    /// at indices 0..N.
    pub fn support(n: usize, other: bool) -> Vec<TargetSpec> {
        let filter = if other {
            ObjectFilter::creature().other()
        } else {
            ObjectFilter::creature()
        };
        (0..n)
            .map(|_| TargetSpec::object(filter.clone()).optional())
            .collect()
    }
}

impl Effect {
    /// "Support N" as it resolves (rule 701.41a): a +1/+1 counter on each
    /// of the creatures chosen for its targets (`TargetSpec::support`, at
    /// indices 0..N); a target left unchosen or gone gets nothing.
    pub fn support(n: usize) -> Effect {
        Effect::seq(
            (0..n)
                .map(|i| Effect::PutCounters {
                    on: Objects::Target(i),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                })
                .collect(),
        )
    }
}

impl Ability {
    /// "When this creature enters, support N." (rule 701.41a, on a
    /// permanent: up to N other target creatures.)
    pub fn support_on_enter(n: usize) -> Ability {
        Ability::triggered(
            Trigger::this_enters(),
            TargetSpec::support(n, true),
            Effect::support(n),
        )
        .with_text(&format!("When this creature enters, support {n}."))
    }
}
