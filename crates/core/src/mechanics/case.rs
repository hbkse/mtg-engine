//! Case cards (rule 720) and the solved keyword (702.169).
//!
//! Rules implemented here:
//! - 205.3h: a Case is an enchantment with the subtype Case
//!   (`CardDefinition::case`); its abilities before "To solve" are
//!   ordinary abilities (`with_ability`).
//! - 720.3 / 720.3a: "To solve — [condition]" (`CardDefinition::to_solve`)
//!   is a triggered ability "At the beginning of your end step, if
//!   [condition] and this Case is not solved, this Case becomes solved",
//!   its "if" an intervening one (603.4: checked as it triggers and again
//!   as it resolves); `Effect::BecomeSolved`.
//! - 720.3b: solved is a designation of the permanent
//!   (`GameObject::solved`), neither an ability nor copiable, gone when it
//!   leaves the battlefield (a new object then, 400.7); filters ask about
//!   it with `ObjectFilter::solved`. Becoming solved is an event
//!   (`GameEvent::BecameSolved`, `Trigger::solves_case`: "whenever you
//!   solve a Case").
//! - 720.3c / 702.169a-d: "Solved — [ability]" (`CardDefinition::solved`):
//!   a static ability applies only as long as this Case is solved (611.3a:
//!   a static effect applying while its condition holds); a triggered
//!   ability triggers only if it's solved (a condition of the trigger
//!   event, `Trigger::While`, 603.2, not an intervening "if"); an
//!   activated ability can be activated only if it's solved (602.5b).
//!
//! Everything is a builder over existing primitives: the engine only knows
//! the designation, the effect giving it and the event it fires.

use crate::ability::{Ability, StaticAbility, Trigger, Who};
use crate::card::{CardDefinition, OracleId};
use crate::effect::{Condition, Effect, Objects};
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::target::ObjectFilter;

/// "This Case is solved" (rule 720.3b), for the conditions it gates.
fn this_is_solved(solved: bool) -> Condition {
    Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().solved(solved),
    }
}

impl CardDefinition {
    /// An enchantment Case (rules 303.6, 205.3h): add its printed
    /// abilities with `with_ability`, then `to_solve` and `solved`.
    pub fn case(oracle_id: OracleId, name: &str, cost: &str) -> Self {
        CardDefinition::enchantment(oracle_id, name, cost).with_subtypes(&["Case"])
    }

    /// "To solve — [condition]" (rule 720.3a): at the beginning of your end
    /// step, if `condition` holds and this Case isn't solved, it becomes
    /// solved. `condition_text` is the condition as printed, with its
    /// period ("You control three or more Detectives."); the ability's text
    /// adds the reminder text.
    pub fn to_solve(self, condition_text: &str, condition: Condition) -> Self {
        self.with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::All(vec![condition, this_is_solved(false)]),
                vec![],
                Effect::BecomeSolved(Objects::This),
            )
            .with_text(&format!(
                "To solve — {condition_text} (If unsolved, solve at the beginning of your end step.)"
            )),
        )
    }

    /// "Solved — [ability]" (rules 702.169b-d): `ability` as printed after
    /// the dash (a triggered or activated ability with its text, which
    /// gains the "Solved — " prefix), working only while this Case is
    /// solved. A static ability applies as long as it's solved; a
    /// triggered one triggers only if it's solved; an activated one can be
    /// activated only if it's solved. Called once for each solved ability.
    pub fn solved(self, ability: Ability) -> Self {
        let solved = this_is_solved(true);
        let prefixed = |text: Option<String>| text.map(|t| format!("Solved — {t}"));
        let ability = match ability {
            // Rule 702.169b.
            Ability::Static(st) => Ability::as_long_as(solved, st),
            // Rule 702.169c.
            Ability::Triggered(mut t) => {
                t.trigger = Trigger::While {
                    trigger: Box::new(t.trigger),
                    condition: solved,
                };
                t.text = prefixed(t.text);
                Ability::Triggered(t)
            }
            // Rule 702.169d.
            Ability::Activated(mut a) => {
                a.condition = Some(match a.condition.take() {
                    None => solved,
                    Some(c) => Condition::All(vec![solved, c]),
                });
                a.text = prefixed(a.text);
                Ability::Activated(a)
            }
            // Rule 702.169b: any other ability (a keyword) is the Case's as
            // long as it's solved.
            other => Ability::as_long_as(
                solved,
                StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached_self(),
                    ability: Box::new(other),
                },
            ),
        };
        self.with_ability(ability)
    }
}

impl Trigger {
    /// "Whenever [who] solve(s) a Case" (rule 720.3a: a Case they control
    /// becomes solved). The Case is `Objects::Triggering`, the player
    /// `PlayerRef::Triggering`.
    pub fn solves_case(who: Who) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::BecameSolved)
                .with(EventPredicate::Player(who))
                .object(ObjectFilter::permanent().subtype("Case")),
        )
    }
}
