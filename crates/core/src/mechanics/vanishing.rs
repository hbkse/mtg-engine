//! Vanishing (rule 702.63): a keyword representing three abilities
//! (702.63a): "Vanishing N" means "This permanent enters with N time
//! counters on it", "At the beginning of your upkeep, if this permanent has
//! a time counter on it, remove a time counter from it" and "When the last
//! time counter is removed from this permanent, sacrifice it." Vanishing
//! without a number is the last two only (702.63b); each instance works
//! separately (702.63c).
//!
//! It's built from existing pieces: `StaticAbility::EntersWithCounters`
//! (614.1c), an upkeep trigger with an intervening "if" (603.4) removing a
//! time counter, and a `Trigger::counters_removed(.., last)` trigger that
//! sacrifices it. `Ability::vanishing(n)` gives the abilities (to grant:
//! "it gains vanishing"), `CardDefinition::vanishing(n)` prints them, and "a
//! permanent with vanishing" is `KeywordAbility::Vanishing`.

use crate::ability::{Ability, StaticAbility, Trigger};
use crate::card::CardDefinition;
use crate::effect::{Amount, Condition, Effect, Objects};
use crate::object::CounterKind;
use crate::target::ObjectFilter;

/// Rule 702.63a: vanishing's upkeep trigger, without its text.
fn upkeep_trigger() -> Ability {
    let time = CounterKind::time;
    Ability::triggered_if(
        Trigger::your_upkeep(),
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().with_counter(time()),
        },
        vec![],
        Effect::RemoveCounters {
            from: Objects::This,
            counter: time(),
            count: Amount::Fixed(1),
        },
    )
}

/// `KeywordAbility::Vanishing`: whether the ability is vanishing's upkeep
/// trigger, with an N or without (702.63a-b).
pub(crate) fn is_vanishing(ability: &Ability) -> bool {
    let (Ability::Triggered(a), Ability::Triggered(vanishing)) = (ability, upkeep_trigger()) else {
        return false;
    };
    a.trigger == vanishing.trigger
        && a.condition == vanishing.condition
        && a.effect == vanishing.effect
}

impl Ability {
    /// "Vanishing N" (`Some(n)`) or "Vanishing" (`None`), rules 702.63a-b:
    /// the keyword's abilities.
    pub fn vanishing(n: Option<u32>) -> Vec<Ability> {
        let time = CounterKind::time;
        let keyword = match n {
            Some(n) => format!("Vanishing {n}"),
            None => "Vanishing".to_string(),
        };
        let mut out = vec![];
        if let Some(n) = n {
            out.push(Ability::Static(StaticAbility::EntersWithCounters {
                filter: ObjectFilter::attached_self(),
                counter: time(),
                count: Amount::Fixed(n as i32),
                condition: None,
            }));
        }
        let counters = match n {
            Some(n) => format!(
                "This permanent enters with {} time counters on it. ",
                super::number_word(n as i32)
            ),
            None => String::new(),
        };
        out.push(
            upkeep_trigger()
            .with_text(&format!(
                "{keyword} ({counters}At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)"
            )),
        );
        out.push(
            Ability::triggered(
                Trigger::counters_removed(ObjectFilter::attached_self(), time(), true),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text(&format!(
                "{keyword} ({counters}At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)"
            )),
        );
        out
    }
}

impl CardDefinition {
    /// "Vanishing N" / "Vanishing" (rule 702.63), printed on this card.
    pub fn vanishing(self, n: Option<u32>) -> Self {
        Ability::vanishing(n)
            .into_iter()
            .fold(self, |c, a| c.with_ability(a))
    }
}
