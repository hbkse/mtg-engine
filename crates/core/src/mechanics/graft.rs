//! Graft (keyword ability 702.58).
//!
//! Rule 702.58a: graft represents both a static ability and a triggered
//! ability. "Graft N" means "This permanent enters with N +1/+1 counters on
//! it" and "Whenever another creature enters, if this permanent has a +1/+1
//! counter on it, you may move a +1/+1 counter from this permanent onto
//! that creature." 702.58b: each instance works separately.
//!
//! How it's built: `CardDefinition::graft(n)` adds the two abilities, a
//! `StaticAbility::EntersWithCounters` on the permanent itself and a
//! triggered ability with an intervening "if" (603.4) whose optional
//! `Effect::MoveCounters` moves one counter onto the entering creature (`Objects::Triggering`;
//! if it has left the battlefield, nothing
//! moves). Nothing in the engine knows about it. It works on any
//! permanent, a land included (Llanowar Reborn).

use crate::ability::{Ability, StaticAbility, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Amount, Condition, Effect, Objects};
use crate::object::CounterKind;
use crate::target::ObjectFilter;

impl CardDefinition {
    /// Graft N (rule 702.58a); the trigger's text is "Graft N" with its
    /// reminder.
    pub fn graft(self, n: i32) -> Self {
        let enters_with = Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(n),
            condition: None,
        });
        let has_counter = Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().with_counter(CounterKind::PlusOnePlusOne),
        };
        let moves = Ability::triggered_if(
            Trigger::enters(ObjectFilter::creature().other()),
            has_counter,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::MoveCounters {
                    from: Objects::This,
                    to: Objects::Triggering,
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: Some(Amount::Fixed(1)),
                }),
            },
        )
        .with_text(&format!(
            "Graft {n} (Whenever another creature enters, if this permanent has a +1/+1 counter on it, you may move a +1/+1 counter from this permanent onto that creature.)"
        ));
        self.with_ability(enters_with).with_ability(moves)
    }
}
