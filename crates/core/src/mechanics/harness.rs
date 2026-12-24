//! Harness (keyword action 701.64) and ∞ (keyword ability 702.186).
//! Harnessed is a designation of a permanent (`GameObject::harnessed`, set
//! by `Effect::Harness`, rules 701.64a-b), a marker `ObjectFilter::harnessed`
//! identifies; it lasts until the permanent leaves the battlefield (a new
//! object then, 400.7). An ∞ ability is a static ability that grants the
//! ability after the ∞ while its permanent is harnessed: a conditional
//! "[this permanent] has [ability]", so the engine grants it like any other
//! (layer 6).

use crate::ability::{Ability, StaticAbility};
use crate::effect::{Condition, Objects};
use crate::target::ObjectFilter;

impl Ability {
    /// "∞ — [Ability]" (rules 702.186a-b): "As long as this permanent is
    /// harnessed, it has [ability]." The ability carries its own text.
    pub fn infinity(ability: Ability) -> Ability {
        Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().harnessed(true),
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(ability),
            },
        )
    }
}
