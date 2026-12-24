//! Amplify (rule 702.38): "Amplify N" means "As this object enters, reveal
//! any number of cards from your hand that share a creature type with it.
//! This permanent enters with N +1/+1 counters on it for each card
//! revealed this way. You can't reveal this card or any other cards that
//! are entering the battlefield at the same time as this card" (702.38a):
//! `StaticAbility::Amplify`, asked as it enters (614.12a) with
//! `Decision::EnterRevealing`.
//!
//! - Its creature types are those it has as it would exist on the
//!   battlefield (614.12). The cards entering with it have left the hand
//!   by the time it's asked.
//! - 702.38b: each instance works separately: each asks, and may reveal
//!   the same cards.
//! - The counters are among those it enters with, which replacement
//!   effects modify (614.16).

use crate::ability::{Ability, StaticAbility};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::{EnteringChoice, GameState};
use crate::target::SharedQuality;

impl Ability {
    /// Amplify N (rule 702.38a).
    pub fn amplify(n: u32) -> Ability {
        Ability::Static(StaticAbility::Amplify(n))
    }
}

/// The N of each amplify ability the entering permanent has (702.38b).
pub(crate) fn instances(s: &GameState, id: ObjectId) -> Vec<u32> {
    crate::engine::zones::entry_abilities(s, id)
        .into_iter()
        .filter_map(|a| match a {
            Ability::Static(StaticAbility::Amplify(n)) => Some(n),
            _ => None,
        })
        .collect()
}

/// Rule 702.38a: the cards in its controller's hand that share a creature
/// type with the entering permanent `id`.
pub(crate) fn candidates(s: &GameState, id: ObjectId) -> Vec<ObjectId> {
    let (Some(chars), Some(obj)) = (
        crate::engine::zones::entry_characteristics(s, id),
        s.object(id),
    ) else {
        return vec![];
    };
    s.player(obj.controller)
        .hand
        .iter()
        .copied()
        .filter(|c| {
            s.characteristics_arc(*c).is_some_and(|c| {
                crate::engine::targets::shares_quality(SharedQuality::CreatureType, &chars, &c)
            })
        })
        .collect()
}

/// Answers a `Decision::EnterRevealing`: the chosen cards are revealed
/// (701.20a), and how many is kept for this instance's counters.
pub(crate) fn answer(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    chosen: &[ObjectId],
) -> Result<(), InvalidAction> {
    for (i, id) in chosen.iter().enumerate() {
        if !candidates.contains(id) || chosen[..i].contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: msg!("errors-cant-be-chosen", object = id.to_string()),
            });
        }
    }
    s.pending = None;
    let player = s.object(object).map_or(PlayerId(0), |o| o.controller);
    for id in chosen {
        s.log(msg!(
            "log-reveals-for",
            player = s.player_arg(player),
            card = s.name_arg(*id),
            source = s.name_arg(object)
        ));
    }
    crate::visibility::show(s, chosen, None, crate::visibility::RevealEnds::Effect);
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.amplified.push(chosen.len() as u32);
    }
    Ok(())
}

/// The +1/+1 counters its amplify abilities have it enter with.
pub(crate) fn counters(
    s: &GameState,
    id: ObjectId,
    entering: &EnteringChoice,
) -> Vec<(CounterKind, u32)> {
    instances(s, id)
        .into_iter()
        .zip(&entering.amplified)
        .map(|(n, revealed)| (CounterKind::PlusOnePlusOne, n * revealed))
        .filter(|(_, n)| *n > 0)
        .collect()
}
