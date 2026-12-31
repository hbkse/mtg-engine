//! Riot (rule 702.136): a static ability (`StaticAbility::Riot`) that is an
//! "as this enters" choice (rule 614.12): the permanent enters with an
//! additional +1/+1 counter or gains haste. It's asked as the permanent
//! enters (`zones::ask_enter_choice`, `EnterChoiceKind::Riot`) once for each
//! instance it has then (702.136b), printed or granted by another
//! permanent's static ability (614.12: the replacement effects that apply
//! are those of the permanent as it would exist on the battlefield).

use crate::ability::{Ability, Keyword, StaticAbility};
use crate::effect::Amount;
use crate::i18n::msg;
use crate::ids::ObjectId;
use crate::object::CounterKind;
use crate::state::{ContinuousEffect, ContinuousEffectKind, Duration, EnteringChoice, GameState};

impl Ability {
    /// "This creature enters with your choice of [a counter of each of
    /// `options`]" (rules 614.1c, 614.12), `count` different kinds
    /// (`StaticAbility::EntersWithCounterChoice`). Riot's choice is the same
    /// shape with haste for the other option, so it lives beside it.
    pub fn enters_with_counter_choice(options: Vec<CounterKind>, count: u32) -> Ability {
        Ability::Static(StaticAbility::EntersWithCounterChoice {
            options,
            count: Amount::Fixed(count as i32),
            repeats: false,
        })
    }

    /// "This creature enters with a [counter of any of `options`] on it for
    /// each [...]" (rules 614.1c, 614.12): `count` counters, each of the kind
    /// its controller chooses.
    pub fn enters_with_counters_of_choice(options: Vec<CounterKind>, count: Amount) -> Ability {
        Ability::Static(StaticAbility::EntersWithCounterChoice {
            options,
            count,
            repeats: true,
        })
    }

    /// Riot (rule 702.136a).
    pub fn riot() -> Ability {
        Ability::Static(StaticAbility::Riot)
    }
}

/// Rule 702.136b: how many riot abilities the entering permanent has.
pub(crate) fn instances(s: &GameState, id: ObjectId) -> u32 {
    crate::engine::zones::entry_abilities(s, id)
        .iter()
        .filter(|a| matches!(a, Ability::Static(StaticAbility::Riot)))
        .count() as u32
}

/// Answers one riot choice for the entering permanent `id`: the counter is
/// put on it as it enters (`counters`); haste, it gains now, with no
/// duration (611.2a: while it stays on the battlefield).
pub(crate) fn answer(s: &mut GameState, id: ObjectId, counter: bool) {
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == id) {
        e.riots.push(counter);
    }
    if counter {
        s.log(msg!("log-riot-counter", card = s.name_arg(id)));
        return;
    }
    let timestamp = s.next_timestamp;
    s.next_timestamp += 1;
    let origin = s.resolving_origin();
    s.continuous_effects.push(ContinuousEffect {
        origin,
        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Haste))),
        affected: vec![id],
        duration: Duration::Permanent,
        timestamp,
        key: None,
    });
    s.log(msg!("log-riot-haste", card = s.name_arg(id)));
}

/// The +1/+1 counters the riot choices have it enter with.
pub(crate) fn counters(entering: &EnteringChoice) -> Vec<(CounterKind, u32)> {
    let n = entering.riots.iter().filter(|c| **c).count() as u32;
    if n == 0 {
        vec![]
    } else {
        vec![(CounterKind::PlusOnePlusOne, n)]
    }
}
