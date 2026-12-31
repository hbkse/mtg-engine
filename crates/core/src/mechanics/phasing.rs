//! Phasing (rule 702.26): a status of a permanent (110.5). A phased-out
//! permanent is treated as though it doesn't exist (702.26b), so the engine
//! takes it out of the battlefield list and gives it `Zone::PhasedOut`,
//! keeping the same object (no zone change, 702.26d: its id, counters,
//! damage, control and the continuous effects already on it stay; nothing
//! triggers on leaving or entering). Filters, targeting, statics, combat
//! and state-based actions all look only at the battlefield, so none of
//! them sees it. `phase` is where permanents phase in and out, for the
//! untap step (`untap_step`, an extension point called from
//! `turn::untap_step`) and for effects (`Effect::PhaseOut`,
//! `PhaseOutUntilSourceLeaves`, `PhaseInAndOut`).
//!
//! Rules embodied: 702.26b (phased out: treated as nonexistent, removed
//! from combat, 506.4); 702.26c (phasing in); 702.26d (no zone change);
//! 702.26f ("for as long as" effects tracking it end); 702.26g-h (the
//! Auras and Equipment attached to it phase out indirectly with it and in
//! with it); 702.26a / 502.1 (what the active player controlled when it
//! phased out phases in during their untap step, and at the same time what
//! they control with `Keyword::Phasing` phases out); 603.10b (abilities
//! that trigger on phasing out look back in time); 610.4-610.4d (phasing
//! out "until" a permanent leaves the battlefield); 101.2 ("can't phase
//! out", `Restriction::CantPhaseOut`).

use crate::ability::Keyword;
use crate::effect::{Effect, Objects};
use crate::engine::asker::Asker;
use crate::engine::triggers;
use crate::event::GameEvent;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::{PhasedOut, PhasedOutUntilLeaves};
use crate::state::{Duration, GameState, ResolutionContext};
use crate::target::ObjectFilter;
use crate::zone::Zone;

impl Effect {
    /// "[These permanents] phase out" (rule 702.26b).
    pub fn phase_out(what: Objects) -> Effect {
        Effect::PhaseOut {
            what,
            cant_phase_in: None,
        }
    }
}

/// The permanents attached to `id`, and those attached to them, in turn
/// (rule 702.26g), that `can` phase out.
fn attached_to(s: &GameState, id: ObjectId, can: &impl Fn(ObjectId) -> bool) -> Vec<ObjectId> {
    let mut out = vec![];
    let mut frontier = vec![id];
    while let Some(host) = frontier.pop() {
        for o in s.permanents() {
            if o.attached_to == Some(host) && o.id != id && !out.contains(&o.id) && can(o.id) {
                out.push(o.id);
                frontier.push(o.id);
            }
        }
    }
    out
}

/// How long the permanents phasing out directly stay out.
#[derive(Clone, Debug)]
pub(crate) enum Hold {
    /// Until their controller's next untap step (rule 702.26a).
    None,
    /// They can't phase in for this long (rules 611.2a-b).
    CantPhaseIn(Duration),
    /// Until this permanent leaves the battlefield.
    UntilLeaves(PhasedOutUntilLeaves),
}

/// "[These] phase out", for `block` if they can't phase in for a while.
pub(crate) fn phase_out(s: &mut GameState, ids: &[ObjectId], block: Option<Duration>) {
    phase(s, &[], ids, block.map_or(Hold::None, Hold::CantPhaseIn));
}

/// "[These] phase out until [source] leaves the battlefield". A source that
/// left already leaves nothing to wait for: they don't phase out (rules
/// 610.4b-c).
pub(crate) fn phase_out_until_leaves(
    s: &mut GameState,
    ids: &[ObjectId],
    source: ObjectId,
    tapped: bool,
) {
    // Rule 702.26d: a phased-out source hasn't left the battlefield.
    if s.object(source)
        .is_some_and(|o| matches!(o.zone, Zone::Battlefield | Zone::PhasedOut))
    {
        phase(
            s,
            &[],
            ids,
            Hold::UntilLeaves(PhasedOutUntilLeaves { source, tapped }),
        );
    }
}

/// Permanents phase in and out at the same time (rules 702.26a, 502.1):
/// `back`, phased out directly, phase in with what phased out indirectly
/// with them; `out` phase out directly, and everything attached to them
/// indirectly with them (702.26g; only indirectly, if both, 702.26h).
pub(crate) fn phase(s: &mut GameState, back: &[ObjectId], out: &[ObjectId], hold: Hold) {
    let mut all: Vec<(ObjectId, Option<ObjectId>)> = vec![];
    {
        let _layers = s.layer_session();
        // Rule 101.2: "can't phase out" wins.
        let can = |id: ObjectId| !s.cant_phase_out(id);
        let direct: Vec<ObjectId> = out
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()) && can(*id))
            .collect();
        for id in &direct {
            for a in attached_to(s, *id, &can) {
                if !all.iter().any(|(x, _)| *x == a) {
                    all.push((a, Some(*id)));
                }
            }
        }
        for id in direct {
            if !all.iter().any(|(x, _)| *x == id) {
                all.push((id, None));
            }
        }
    }
    // Rules 702.26c / 101.2: "permanents can't phase in".
    let back: &[ObjectId] = if !back.is_empty() && permanents_cant_phase_in(s) {
        &[]
    } else {
        back
    };
    if all.is_empty() && back.is_empty() {
        return;
    }
    // Rule 603.10b: abilities that trigger on phasing out look back in
    // time, to when everything phasing out was still there.
    for (id, _) in &all {
        triggers::fire(s, GameEvent::PhasedOut { object: *id });
    }
    for (id, with) in all {
        // Rule 506.4: it's removed from combat.
        crate::engine::combat::remove_from_combat(s, id);
        s.battlefield.retain(|x| *x != id);
        let name = s.name_arg(id);
        if let Some(o) = s.object_mut(id) {
            o.zone = Zone::PhasedOut;
            o.phased_out = Some(PhasedOut {
                controller: o.controller,
                with,
                cant_phase_in: match &hold {
                    Hold::CantPhaseIn(d) if with.is_none() => Some(d.clone()),
                    _ => None,
                },
                until_leaves: match &hold {
                    Hold::UntilLeaves(u) if with.is_none() => Some(u.clone()),
                    _ => None,
                },
            });
        }
        s.log(msg!("log-phases-out", card = name));
        super::prepare::phased_out(s, id);
    }
    let mut came_back = vec![];
    for id in back {
        phase_in(s, *id, &mut came_back);
    }
    // Rule 702.26f: "for as long as" effects tracking what phased out end.
    crate::engine::zones::end_lapsed_durations(s);
    // Rule 702.26b: nor does what phased out give anyone control; and a
    // control-changing effect may have ended while a permanent was out.
    crate::engine::control::settle(s);
    for id in came_back {
        super::prepare::phased_in(s, id);
        triggers::fire(s, GameEvent::PhasedIn { object: id });
    }
}

/// Extension point, rules 702.26a / 502.1: as the untap step begins,
/// before anything untaps, the active player's permanents with phasing
/// phase out, and simultaneously those that phased out directly under
/// their control phase in, unless an effect says they can't yet: one "until
/// the end of your next turn" that hasn't ended, a "for as long as" one
/// that still holds (611.2b), or one until another permanent leaves the
/// battlefield (610.4a). A turn without an untap step has none of it (702.26m), and
/// several instances of phasing are one (702.26p). What's attached keeps
/// `attached_to` throughout, so nothing becomes attached or unattached
/// (702.26j). Rule 703.4a.
pub(crate) fn untap_step(s: &mut GameState) {
    let ap = s.turn.active_player;
    let back: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| {
            o.phased_out.as_ref().is_some_and(|p| {
                p.controller == ap
                    && p.with.is_none()
                    && p.until_leaves.is_none()
                    && !held_out(s, p)
            })
        })
        .map(|o| o.id)
        .collect();
    let out: Vec<ObjectId> = {
        let _layers = s.layer_session();
        s.permanents_controlled_by(ap)
            .into_iter()
            .filter(|id| s.has_keyword(*id, Keyword::Phasing))
            .collect()
    };
    phase(s, &back, &out, Hold::None);
}

/// Rule 610.4: `source` left the battlefield: what phased out until then
/// phases in immediately after that event, whatever else left at the same
/// time gone too (`zones::return_until_exiled`, `until_ended`).
pub(crate) fn source_left(s: &mut GameState, source: ObjectId) {
    let back: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| {
            o.phased_out
                .as_ref()
                .and_then(|p| p.until_leaves.as_ref())
                .is_some_and(|u| u.source == source)
        })
        .map(|o| o.id)
        .collect();
    s.until_returns.extend(back);
}

/// Rules 610.4 / 610.4d: the event these phased-out permanents waited for
/// happened: they phase in together, tapped if the effect says so (rule
/// 110.5b: that's no event of becoming tapped).
pub(crate) fn until_ended(s: &mut GameState, ids: &[ObjectId]) {
    // Rule 101.2: if permanents can't phase in now, they do in a later
    // untap step (702.26a), and not "this way".
    let stay = permanents_cant_phase_in(s);
    let mut back = vec![];
    for id in ids {
        if let Some(o) = s.object_mut(*id)
            && let Some(until) = o.phased_out.as_mut().and_then(|p| p.until_leaves.take())
            && !stay
        {
            o.tapped |= until.tapped;
            back.push(*id);
        }
    }
    phase(s, &back, &[], Hold::None);
}

/// Whether an effect says this phased-out permanent can't phase in yet
/// (rule 101.2).
fn held_out(s: &GameState, phased: &PhasedOut) -> bool {
    phased
        .cant_phase_in
        .as_ref()
        .is_some_and(|d| crate::engine::zones::duration_holds(s, d))
}

/// Rule 611.2b: a "for as long as" that kept a permanent from phasing in is
/// over once its condition stops being true; it doesn't start again.
pub(crate) fn end_lapsed_holds(s: &mut GameState) {
    let over: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| {
            o.phased_out
                .as_ref()
                .is_some_and(|p| p.cant_phase_in.is_some() && !held_out(s, p))
        })
        .map(|o| o.id)
        .collect();
    for id in over {
        if let Some(p) = s.object_mut(id).and_then(|o| o.phased_out.as_mut()) {
            p.cant_phase_in = None;
        }
    }
}

/// The permanents that phased out directly, may phase in and match `filter`
/// as they'd be if everything were phased in, for the resolution `ctx`.
pub(crate) fn phased_out_matching(
    s: &GameState,
    ctx: &ResolutionContext,
    filter: &ObjectFilter,
) -> Vec<ObjectId> {
    let out: Vec<(ObjectId, bool)> = s
        .objects
        .values()
        .filter_map(|o| {
            let p = o.phased_out.as_ref()?;
            Some((o.id, p.with.is_none() && !held_out(s, p)))
        })
        .collect();
    let mut there = s.clone();
    for (id, _) in &out {
        if let Some(o) = there.object_mut(*id) {
            o.zone = Zone::Battlefield;
            o.phased_out = None;
        }
        there.battlefield.push(*id);
    }
    // "That permanent" is one of them (rule 603.7c), named or a target: it
    // would be found if it were there.
    let filter = &ctx.capture(&there, filter);
    out.into_iter()
        .filter(|(id, direct)| {
            *direct
                && crate::engine::targets::object_matches(
                    &there,
                    filter,
                    *id,
                    Asker::new(ctx.controller, Some(ctx.source)),
                )
        })
        .map(|(id, _)| id)
        .collect()
}

/// Rules 702.26c / 101.2: whether a permanent's "permanents can't phase
/// in" functions.
fn permanents_cant_phase_in(s: &GameState) -> bool {
    let _layers = s.layer_session();
    s.static_sources().any(|o| {
        s.active_statics(o)
            .iter()
            .any(|st| matches!(st, crate::ability::StaticAbility::PermanentsCantPhaseIn))
    })
}

/// Rule 702.26c: `id` phases in, and with it what phased out indirectly
/// with it (702.26g), attached as before; `came_back` collects them.
fn phase_in(s: &mut GameState, id: ObjectId, came_back: &mut Vec<ObjectId>) {
    let with_it: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| o.phased_out.as_ref().is_some_and(|p| p.with == Some(id)))
        .map(|o| o.id)
        .collect();
    let name = s.name_arg(id);
    if let Some(o) = s.object_mut(id) {
        o.zone = Zone::Battlefield;
        o.phased_out = None;
        s.battlefield.push(id);
        came_back.push(id);
        s.log(msg!("log-phases-in", card = name));
    }
    for other in with_it {
        phase_in(s, other, came_back);
    }
}

/// "Until the end of your next turn, they can't phase in": as `player`'s
/// turn `turn` ends (its cleanup step, 514.2), that restriction ends for
/// what it held since an earlier turn.
pub(crate) fn turn_ended(s: &mut GameState, player: PlayerId, turn: u32) {
    for o in s.objects.values_mut() {
        if let Some(p) = &mut o.phased_out
            && matches!(p.cant_phase_in, Some(Duration::UntilEndOfYourNextTurn { player: who, turn: from })
                if who == player && turn > from)
        {
            p.cant_phase_in = None;
        }
    }
}
