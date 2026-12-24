//! Tribute (rule 702.104): a static ability (`StaticAbility::Tribute`) that
//! functions as the creature enters (614.1c, 614.12): its controller
//! chooses an opponent (in a two-player game, the only one), and that
//! player may put N additional +1/+1 counters on it as it enters. It's
//! asked of that opponent as an "as this enters" choice
//! (`zones::ask_enter_choice`, `EnterChoiceKind::Tribute`), once for each
//! instance; the counters are that player's (the `CountersPut` event's
//! `by`). Paying is recorded on the permanent (`GameObject::tribute_paid`),
//! which "if tribute wasn't paid" abilities check (702.104b,
//! `Condition::tribute_not_paid`): judged on the permanent as it is, or
//! as it last existed once it has left.

use crate::ability::{Ability, StaticAbility};
use crate::effect::{Condition, Objects};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::{EnteringChoice, GameState};
use crate::target::{FilterZone, ObjectFilter};

impl Ability {
    /// Tribute N (rule 702.104a).
    pub fn tribute(n: u32) -> Ability {
        Ability::Static(StaticAbility::Tribute(n))
    }
}

impl Condition {
    /// "If tribute wasn't paid" (rule 702.104b): about this permanent, as
    /// it is or last existed. Used as an intervening "if" (603.4) on its
    /// "when this creature enters" ability.
    pub fn tribute_not_paid() -> Condition {
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::in_zone(FilterZone::Any).tribute_paid(false),
        }
    }
}

/// Rule 702.104a: the N of each tribute ability the entering permanent has.
pub(crate) fn instances(s: &GameState, id: ObjectId) -> Vec<u32> {
    crate::engine::zones::entry_abilities(s, id)
        .iter()
        .filter_map(|a| match a {
            Ability::Static(StaticAbility::Tribute(n)) => Some(*n),
            _ => None,
        })
        .collect()
}

/// Records one tribute answer for the entering permanent `id`: `opponent`
/// (the player asked) paid it or not.
pub(crate) fn answer(
    s: &mut GameState,
    id: ObjectId,
    opponent: Option<PlayerId>,
    n: u32,
    paid: bool,
) {
    let by = opponent.filter(|_| paid);
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == id) {
        e.tributes.push((by, n));
    }
    if paid {
        if let Some(o) = s.object_mut(id) {
            o.tribute_paid = true;
        }
        if let Some(p) = by {
            s.log(msg!(
                "log-tribute-paid",
                player = s.player_arg(p),
                card = s.name_arg(id),
                count = n
            ));
        }
    } else {
        s.log(msg!("log-tribute-not-paid", card = s.name_arg(id)));
    }
}

/// The +1/+1 counters paid as tribute, each put by the opponent who paid.
pub(crate) fn counters(
    _s: &GameState,
    entering: &EnteringChoice,
) -> Vec<(CounterKind, u32, Option<PlayerId>)> {
    entering
        .tributes
        .iter()
        .filter_map(|(by, n)| by.map(|p| (CounterKind::PlusOnePlusOne, *n, Some(p))))
        .collect()
}
