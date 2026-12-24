//! Unleash (rule 702.98): a keyword that represents two static abilities
//! (702.98a). The first, "You may have this permanent enter with an
//! additional +1/+1 counter on it", is `StaticAbility::Unleash`, an "as
//! this enters" choice (rule 614.12) asked as the permanent enters
//! (`zones::ask_enter_choice`, `EnterChoiceKind::Unleash`), once for each
//! instance it has then. The second, "This permanent can't block as long
//! as it has a +1/+1 counter on it", is a conditional restriction built
//! from existing pieces: any +1/+1 counter stops it blocking, not only the
//! unleash one.

use crate::ability::{Ability, Restriction, StaticAbility};
use crate::card::CardDefinition;
use crate::effect::{Condition, Objects};
use crate::i18n::msg;
use crate::ids::ObjectId;
use crate::object::CounterKind;
use crate::state::{EnteringChoice, GameState};
use crate::target::ObjectFilter;

impl CardDefinition {
    /// Unleash (rule 702.98a): both of its abilities.
    pub fn unleash(self) -> CardDefinition {
        self.with_ability(Ability::Static(StaticAbility::Unleash))
            .with_ability(Ability::as_long_as(
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().with_counter(CounterKind::PlusOnePlusOne),
                },
                StaticAbility::Restriction {
                    filter: ObjectFilter::attached_self(),
                    restriction: Restriction::CantBlock,
                },
            ))
    }
}

/// How many unleash abilities the entering permanent has.
pub(crate) fn instances(s: &GameState, id: ObjectId) -> u32 {
    crate::engine::zones::entry_abilities(s, id)
        .iter()
        .filter(|a| matches!(a, Ability::Static(StaticAbility::Unleash)))
        .count() as u32
}

/// Answers one unleash choice for the entering permanent `id` (`true`: it
/// enters with the additional +1/+1 counter).
pub(crate) fn answer(s: &mut GameState, id: ObjectId, counter: bool) {
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == id) {
        e.unleashes.push(counter);
    }
    if counter {
        s.log(msg!("log-unleash-counter", card = s.name_arg(id)));
    }
}

/// The +1/+1 counters the unleash choices have it enter with.
pub(crate) fn counters(entering: &EnteringChoice) -> Vec<(CounterKind, u32)> {
    let n = entering.unleashes.iter().filter(|c| **c).count() as u32;
    if n == 0 {
        vec![]
    } else {
        vec![(CounterKind::PlusOnePlusOne, n)]
    }
}
