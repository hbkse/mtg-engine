//! Skulk (rule 702.118): an evasion ability (702.118a). "A creature with
//! skulk can't be blocked by creatures with greater power" (702.118b).
//!
//! It's built from existing pieces: a static restriction on blocking this
//! creature (`Restriction::CantBeBlockedBy`, rule 509.1b) by creatures
//! whose power is at least this creature's power plus one, both judged as
//! blockers are declared. Multiple instances are redundant (702.118c): each
//! is the same restriction.

use crate::ability::{Ability, Restriction, StaticAbility};
use crate::effect::{Amount, Objects, Quantity};
use crate::target::ObjectFilter;

impl Ability {
    /// Skulk (rule 702.118b): "This creature can't be blocked by creatures
    /// with greater power."
    pub fn skulk() -> Ability {
        let this_power = Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        };
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().min_power_amount(Amount::Plus(Box::new(this_power), 1)),
            ),
        })
    }
}
