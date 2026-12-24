//! Adapt (keyword action 701.46): +1/+1 counters unless it has some.

use crate::effect::{Effect, Objects};

impl Effect {
    /// Adapt N (rule 701.46a): "If this permanent has no +1/+1 counters on
    /// it, put N +1/+1 counters on it."
    pub fn adapt(n: u32) -> Effect {
        Effect::Adapt(n)
    }
    /// "The next time [these] adapt this turn, [each] adapts as though it
    /// had no +1/+1 counters on it" (rules 701.46a, 611.2a).
    pub fn next_adapt_ignores_counters(what: Objects) -> Effect {
        Effect::NextAdaptIgnoresCounters(what)
    }
}
