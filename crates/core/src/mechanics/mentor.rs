//! Mentor (rule 702.134): a triggered ability, built from
//! `Trigger::this_attacks` and `Effect::Mentor`, which puts the counter and
//! fires `GameEvent::Mentored`, "whenever this creature mentors a creature"
//! (702.134c, `Trigger::mentors`). "Whenever this creature attacks, put a +1/+1
//! counter on target attacking creature with power less than this
//! creature's power" (702.134a). The power comparison is part of the
//! target's filter, so it's judged as the target is chosen and again as
//! the ability resolves (608.2b: a target that no longer has lesser power
//! is illegal, and the ability does nothing); "this creature's power" is
//! its power as it last existed if it has left the battlefield (113.7a,
//! `Objects::This`). Each instance is its own triggered ability, so
//! several trigger separately (702.134b).

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, Objects, Quantity};
use crate::event::{EventFilter, EventKind};
use crate::target::{ObjectFilter, TargetSpec};

impl Ability {
    /// Mentor (rule 702.134a).
    pub fn mentor() -> Ability {
        let lesser = ObjectFilter::creature()
            .attacking()
            .max_power_amount(Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                -1,
            ));
        Self::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(lesser)],
            Effect::Mentor(Objects::Target(0)),
        )
        .with_text("Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)")
    }
}

impl Trigger {
    /// "Whenever [mentor] mentors a creature" (rule 702.134c): a mentor
    /// ability of it resolves. The mentor is `Objects::Triggering`, the
    /// creature it mentored `Objects::TriggeringOther`.
    pub fn mentors(mentor: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Mentored).object(mentor))
    }
}
