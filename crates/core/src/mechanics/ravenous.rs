//! Ravenous (rule 702.156): "This permanent enters with X +1/+1 counters on
//! it" and "When this permanent enters, if X is 5 or more, draw a card"
//! (702.156a). Both read the X chosen as the spell was cast (107.3m): 0 for a
//! permanent that wasn't a spell, the original's for a copy of the spell.
//! Nothing in the engine knows about it.

use crate::ability::{Ability, StaticAbility, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Amount, Condition, Effect};
use crate::object::CounterKind;
use crate::target::ObjectFilter;

impl CardDefinition {
    /// Ravenous (rule 702.156a).
    pub fn ravenous(self) -> CardDefinition {
        self.with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 5,
                },
                vec![],
                Effect::draw(1),
            )
            .with_text("Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)"),
        )
    }
}
