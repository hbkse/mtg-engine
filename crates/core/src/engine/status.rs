//! Tapping and untapping permanents (rule 701.26) as events, so that
//! "whenever [this] becomes tapped/untapped" abilities trigger (603.2)
//! however the status changed: costs, attacking (508.1f), effects or the
//! untap step (502.3).
//!
//! Rule 603.2e: "becomes tapped/untapped" triggers only when the status
//! actually changes here: tapping a tapped permanent does nothing, and a
//! permanent that enters tapped (`zones`) sets the flag without an event.

use crate::ability::Keyword;
use crate::engine::triggers;
use crate::event::{GameEvent, LastKnown};
use crate::ids::ObjectId;
use crate::object::CounterKind;
use crate::state::GameState;

/// Whether `id` can be tapped for a `{T}` cost or attack: rules 302.6 and
/// 602.5a (continuous control since the turn began) unless it has haste
/// (702.10b-c).
pub(crate) fn can_tap_creature(s: &GameState, id: ObjectId) -> bool {
    let Some(obj) = s.object(id) else {
        return false;
    };
    !s.characteristics_arc(id).is_some_and(|c| c.is_creature())
        || !obj.summoning_sick
        || s.has_keyword(id, Keyword::Haste)
}

/// Rule 701.26a: taps a permanent; only untapped permanents can be tapped.
/// Rule 110.5d: only permanents have a status.
/// Returns whether the status changed.
pub(crate) fn tap(s: &mut GameState, id: ObjectId) -> bool {
    tap_for(s, id, None, None)
}

/// Rule 508.1f: taps a creature as it's declared an attacker (the event
/// says so: "if it isn't being declared as an attacker").
pub(crate) fn tap_attacking(s: &mut GameState, id: ObjectId) -> bool {
    tap_with(s, id, None, None, true)
}

/// Taps a permanent to pay a cost: a teamwork cost (rule 702.194a:
/// "whenever [this] becomes tapped to pay a teamwork cost"), or `cost_of`'s
/// crew (702.122b) or saddle (702.171c) cost.
pub(crate) fn tap_for(
    s: &mut GameState,
    id: ObjectId,
    paid_for: Option<crate::ability::TapCost>,
    cost_of: Option<ObjectId>,
) -> bool {
    tap_with(s, id, paid_for, cost_of, false)
}

fn tap_with(
    s: &mut GameState,
    id: ObjectId,
    paid_for: Option<crate::ability::TapCost>,
    cost_of: Option<ObjectId>,
    attacking: bool,
) -> bool {
    let changed = set_tapped(s, id);
    if changed {
        became_tapped(s, id, paid_for, cost_of, attacking);
    }
    changed
}

/// Rule 701.26a: turns an untapped permanent sideways. The event is fired
/// separately (`became_tapped`), once everything tapped or untapped with it
/// has changed.
fn set_tapped(s: &mut GameState, id: ObjectId) -> bool {
    if s.object(id).is_some_and(|o| !o.tapped) {
        crate::mechanics::face_down::turn_up_first(s, id);
    }
    let Some(obj) = s
        .object_mut(id)
        .filter(|o| !o.tapped && o.is_on_battlefield())
    else {
        return false;
    };
    obj.tapped = true;
    true
}

fn became_tapped(
    s: &mut GameState,
    id: ObjectId,
    paid_for: Option<crate::ability::TapCost>,
    cost_of: Option<ObjectId>,
    attacking: bool,
) {
    let resolving = s.resolving_controller();
    let Some(controller) = s.object(id).map(|o| o.controller) else {
        return;
    };
    // Rules 701.26a / 603.2: who tapped it: the controller of the spell or
    // ability whose effect taps it; a cost (601.2h, 602.2b), attacking
    // (508.1f) or regenerating (701.19a) is its controller tapping it.
    let cause = Some(resolving.unwrap_or(controller));
    // Rule 608.2h: as it was tapped, for looking back at who paid the cost.
    let as_tapped = paid_for.and_then(|_| {
        let o = s.object(id)?;
        let was = LastKnown::new(s.characteristics_arc(id)?, controller, o.card.is_token);
        Some(std::sync::Arc::new(was.owned_by(o.owner)))
    });
    triggers::fire(
        s,
        GameEvent::Tapped {
            object: id,
            paid_for,
            cost_of,
            cause,
            attacking,
            as_tapped,
        },
    );
}

/// Rules 701.26a-b / 603.2: these permanents tap and those untap at the same
/// time: whether each can is judged before any of them changes, and
/// "becomes tapped/untapped" abilities see all of them changed. Returns the
/// ones that became tapped.
pub(crate) fn tap_and_untap(
    s: &mut GameState,
    tap: &[ObjectId],
    untap: &[ObjectId],
) -> Vec<ObjectId> {
    let can_untap: Vec<ObjectId> = {
        let s: &GameState = s;
        let _layers = s.layer_session();
        untap
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.tapped) && !s.cant_become_untapped(*id))
            .collect()
    };
    let mut tapped = tap.to_vec();
    tapped.retain(|id| set_tapped(s, *id));
    let (stunned, mut untapped): (Vec<ObjectId>, Vec<ObjectId>) =
        can_untap.into_iter().partition(|id| is_stunned(s, *id));
    untapped.retain(|id| set_untapped(s, *id));
    for id in stunned {
        remove_stun_counter(s, id);
    }
    for id in &tapped {
        became_tapped(s, *id, None, None, false);
    }
    for id in untapped {
        triggers::fire(s, GameEvent::Untapped { object: id });
    }
    tapped
}

/// Rule 701.26b: untaps a permanent; only tapped permanents can be untapped.
pub(crate) fn untap(s: &mut GameState, id: ObjectId) -> bool {
    // Rules 701.26b / 101.2: "can't become untapped" wins over whatever
    // would untap it; it doesn't "become untapped", so a stun counter on it
    // stays too (122.1d).
    if s.cant_become_untapped(id) {
        return false;
    }
    if is_stunned(s, id) {
        remove_stun_counter(s, id);
        return false;
    }
    let changed = set_untapped(s, id);
    if changed {
        triggers::fire(s, GameEvent::Untapped { object: id });
    }
    changed
}

/// Rule 122.1d: "If a permanent with a stun counter on it would become
/// untapped, instead remove a stun counter from it", however it would untap
/// (the untap step or an effect).
fn is_stunned(s: &GameState, id: ObjectId) -> bool {
    s.object(id)
        .is_some_and(|o| o.tapped && o.is_on_battlefield() && o.counter(&CounterKind::stun()) > 0)
}

/// Rule 122.1d: what happens instead of a stunned permanent untapping. It
/// stays tapped even if the counter can't be removed (101.2).
fn remove_stun_counter(s: &mut GameState, id: ObjectId) {
    crate::engine::resolve::remove_counters(s, id, &CounterKind::stun(), 1, None);
}

/// Rule 701.26b: turns a tapped permanent upright, one no stun counter keeps
/// tapped. The event is fired separately, as for `set_tapped`.
fn set_untapped(s: &mut GameState, id: ObjectId) -> bool {
    let Some(obj) = s
        .object_mut(id)
        .filter(|o| o.tapped && o.is_on_battlefield())
    else {
        return false;
    };
    obj.tapped = false;
    true
}
