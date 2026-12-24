//! Fading (rule 702.32): a keyword representing two abilities (702.32a):
//! "Fading N" means "This permanent enters with N fade counters on it" and
//! "At the beginning of your upkeep, remove a fade counter from this
//! permanent. If you can't, sacrifice the permanent."
//!
//! Unlike vanishing (702.63) the trigger has no intervening "if" and taking
//! the last counter off doesn't sacrifice it: the first upkeep with no fade
//! counter to remove does, however the others went ("Remove a fade counter
//! from this creature: ..."). It's built from existing pieces:
//! `StaticAbility::EntersWithCounters` (614.1c) and an upkeep trigger.
//! `Ability::fading(n)` gives the abilities (to grant), `CardDefinition::
//! fading(n)` prints them, and "a permanent with fading" is
//! `KeywordAbility::Fading`.

use crate::ability::{Ability, StaticAbility, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Amount, Condition, Effect, Objects};
use crate::object::CounterKind;
use crate::target::ObjectFilter;

impl CounterKind {
    /// A fade counter (rule 702.32a).
    pub fn fade() -> CounterKind {
        CounterKind::Named("fade".to_string())
    }
}

impl Amount {
    /// "The number of fade counters on this permanent", as it is or last
    /// existed (rule 608.2h).
    pub fn fade_counters() -> Amount {
        Amount::Quantity {
            of: Objects::This,
            what: crate::effect::Quantity::Counters(CounterKind::fade()),
        }
    }
}

/// Rule 702.32a: fading's triggered ability, without its text.
fn upkeep_trigger() -> Ability {
    // Rule 400.7: only this permanent, not one its card became since.
    let this = || Objects::Matching(ObjectFilter::attached_self());
    Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::Sequence(vec![
            Effect::RemoveCounters {
                from: this(),
                counter: CounterKind::fade(),
                count: Amount::Fixed(1),
            }
            .named("counters"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("counters"),
                    n: 0,
                },
                Effect::sacrifice(this()),
            ),
        ]),
    )
}

/// `KeywordAbility::Fading`: whether the ability is fading's triggered
/// ability, whatever its N.
pub(crate) fn is_fading(ability: &Ability) -> bool {
    let (Ability::Triggered(a), Ability::Triggered(fading)) = (ability, upkeep_trigger()) else {
        return false;
    };
    a.trigger == fading.trigger && a.effect == fading.effect
}

impl Ability {
    /// "Fading N" (rule 702.32a): the keyword's abilities.
    pub fn fading(n: u32) -> Vec<Ability> {
        let counters = if n == 1 {
            "one fade counter".to_string()
        } else {
            format!("{} fade counters", super::number_word(n as i32))
        };
        vec![
            Ability::Static(StaticAbility::EntersWithCounters {
                filter: ObjectFilter::attached_self(),
                counter: CounterKind::fade(),
                count: Amount::Fixed(n as i32),
                condition: None,
            }),
            upkeep_trigger().with_text(&format!(
                "Fading {n} (This permanent enters with {counters} on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)"
            )),
        ]
    }
}

impl CardDefinition {
    /// "Fading N" (rule 702.32), printed on this card.
    pub fn fading(self, n: u32) -> Self {
        Ability::fading(n)
            .into_iter()
            .fold(self, |c, a| c.with_ability(a))
    }
}
