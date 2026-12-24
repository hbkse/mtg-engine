//! Sunburst (rule 702.44), a static ability that functions as an object
//! enters the battlefield.
//!
//! - 702.44a: "If this object is entering as a creature, ignoring any
//!   type-changing effects that would affect it, it enters with a +1/+1
//!   counter on it for each color of mana spent to cast it. Otherwise, it
//!   enters with a charge counter on it for each color of mana spent to
//!   cast it."
//! - 702.44b: only entering from the stack as a resolving spell, and only
//!   if colored mana was spent on its costs.
//!
//! Built as two "enters with counters" replacement effects (614.1c,
//! `StaticAbility::EntersWithCounters`) counting the colors of mana spent
//! to cast it (`Quantity::ColorsOfManaSpentToCast`, the whole total cost,
//! 601.2h: additional and alternative costs included), one for an object
//! that is a creature by its copiable values (`Predicate::CopiableType`,
//! ignoring type-changing effects) and one for any other. An object that
//! wasn't cast (put onto the battlefield from anywhere else, 702.44b) had
//! no mana spent to cast it, so it gets none; nor does one cast with only
//! colorless mana. Each instance works separately (702.44d).

use crate::ability::{Ability, StaticAbility};
use crate::card::{CardDefinition, CardType};
use crate::effect::{Amount, Objects, Quantity};
use crate::object::CounterKind;
use crate::target::{ObjectFilter, Predicate};

impl CardDefinition {
    /// "Sunburst" (rule 702.44a).
    pub fn sunburst(self) -> Self {
        let [creature, other] = Ability::sunburst();
        self.with_ability(creature).with_ability(other)
    }
}

impl Ability {
    /// Sunburst as the abilities it means, for what gives it to a spell
    /// ("that spell gains sunburst"): one for a creature, one for anything
    /// else (rule 702.44a).
    pub fn sunburst() -> [Ability; 2] {
        let enters_with = |filter: Predicate, counter| {
            Ability::Static(StaticAbility::EntersWithCounters {
                filter: ObjectFilter::attached_self().with(filter),
                counter,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ColorsOfManaSpentToCast,
                },
                condition: None,
            })
        };
        let creature = || Predicate::CopiableType(vec![CardType::Creature]);
        [
            enters_with(creature(), CounterKind::PlusOnePlusOne),
            enters_with(
                Predicate::Not(Box::new(creature())),
                crate::mechanics::station::charge(),
            ),
        ]
    }
}
