//! The game's record of events and the one place events are matched
//! against patterns ([`EventFilter`]), for triggers and for "this turn" /
//! "last turn" queries.
//!
//! Rules embodied here: 700.1: events are recorded as they happen
//! (`record`, called by `triggers::fire`, the single place each event is
//! announced); 603.2: a trigger event matches an event (`live_hits`);
//! 603.10 / 603.10a: looking back in time, an object that left the
//! battlefield or a graveyard is judged as it last existed there (the
//! record every zone change carries); 608.2h / 113.7a: last known
//! information for objects that have moved since. Every reader of events
//! (triggers, "this turn" conditions, counts, cost reductions) matches
//! them here, in `hits`, so they all agree (`crates/core/README.md`,
//! "Moving objects").

use crate::engine::asker::Asker;
use crate::event::{EventFilter, EventKind, EventPredicate, GameEvent, Window};
use crate::ids::{ObjectId, PlayerId};
use crate::lookups::Kinds;
use crate::object::GameObject;
use crate::state::{GameState, ResolutionContext};
use crate::target::{FilterZone, ObjectFilter, Target};
use crate::zone::Zone;
use std::borrow::Cow;
use std::sync::Arc;

use super::targets;

/// Rule 700.1: records an event as it happens.
pub(crate) fn record(s: &mut GameState, event: GameEvent) {
    // Rule 601.2i: the spell became cast.
    if let GameEvent::SpellCast { caster, .. } = &event {
        s.player_mut(*caster).spells_cast_this_game += 1;
    }
    s.history.this_turn.push(event);
}

/// Rule 603.2c: what happens from now on is a new event, not part of the
/// one before (a new instruction, cost, check of state-based actions or
/// turn-based action); see `History::group`.
pub(crate) fn new_group(s: &mut GameState) {
    // Rules 401.4 / 404.3: cards put into a library position or a graveyard
    // together in the group that ended go in their owner's order.
    crate::engine::zones::order_arrivals(s);
    // Rule 700.4: abilities held until the group ended (`HeldTrigger`).
    crate::engine::triggers::release_held(s);
    s.history.group = s.history.group.wrapping_add(1);
    s.history.group_start = s.history.this_turn.len() as u32;
}

/// Rule 603.10a: the characteristics of the permanents on the battlefield
/// just before the current group of simultaneous events (603.2c) began
/// taking permanents off it, taken now if this is the first to leave.
pub(crate) fn before_departures(
    s: &mut GameState,
) -> Arc<std::collections::BTreeMap<ObjectId, Arc<crate::card::CardDefinition>>> {
    let key = (s.turn.number, s.history.group);
    if s.before_departures.group != Some(key) {
        let characteristics = {
            let _layers = s.layer_session();
            s.battlefield
                .iter()
                .filter_map(|id| s.characteristics_arc(*id).map(|c| (*id, c)))
                .collect()
        };
        // Rule 701.15b: who had goaded each.
        let goaded = s
            .battlefield
            .iter()
            .map(|id| (*id, s.goaders(*id)))
            .filter(|(_, by)| !by.is_empty())
            .collect();
        // Rule 208.4b: the base power of each creature with another power.
        let base_power = {
            let _layers = s.layer_session();
            s.battlefield
                .iter()
                .filter_map(|id| Some((*id, base_power_if_other(s, *id)?)))
                .collect()
        };
        let base_toughness = {
            let _layers = s.layer_session();
            s.battlefield
                .iter()
                .filter_map(|id| Some((*id, base_toughness_if_other(s, *id)?)))
                .collect()
        };
        let identities = {
            let _layers = s.layer_session();
            s.battlefield
                .iter()
                .flat_map(|id| remembered_triggers(s, *id))
                .collect()
        };
        s.before_departures = crate::state::BeforeDepartures {
            group: Some(key),
            identities,
            goaded,
            alone_in_combat: alone_in_combat(s),
            base_power,
            base_toughness,
            characteristics: Arc::new(characteristics),
        };
    }
    s.before_departures.characteristics.clone()
}

/// The triggered abilities of `id` with a limit ("triggers only once each
/// turn", "only once", "do this only once each turn"), and those that look
/// back as it leaves and may count how often they resolved ("if this is the
/// first time this ability has resolved this turn"), by their index now, and
/// which abilities they are.
fn remembered_triggers(
    s: &GameState,
    id: ObjectId,
) -> Vec<(ObjectId, usize, crate::object::AbilityIdentity)> {
    s.ability_list(id)
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            matches!(a, crate::ability::Ability::Triggered(t)
                if t.once_per_turn || t.once_ever || t.do_only_once_each_turn
                    || t.trigger.is_leaves_the_battlefield() || t.trigger.is_losing_control())
        })
        .map(|(i, _)| (id, i, s.ability_identity(id, i)))
        .collect()
}

/// Rule 603.10a: `remembered_triggers` of `id` just before the current group
/// of simultaneous events began taking permanents off the battlefield, or
/// (one that wasn't there then) as they are now.
pub(crate) fn triggers_before_departures(
    s: &GameState,
    id: ObjectId,
) -> Vec<(ObjectId, usize, crate::object::AbilityIdentity)> {
    if as_before_departures(s, id).is_none() {
        return remembered_triggers(s, id);
    }
    let before = s.before_departures.identities.iter();
    before.filter(|(o, ..)| *o == id).cloned().collect()
}

/// Rules 603.10a / 701.15b: who had goaded permanent `id`, which is leaving
/// the battlefield, before the first of this group left (or as it is now, if
/// it wasn't there then).
pub(crate) fn goaded_before_departures(s: &GameState, id: ObjectId) -> Vec<PlayerId> {
    if s.before_departures.characteristics.contains_key(&id) {
        return s
            .before_departures
            .goaded
            .get(&id)
            .cloned()
            .unwrap_or_default();
    }
    s.goaders(id)
}

/// Rule 506.5: the only permanent attacking and the only one blocking, if
/// there's one.
fn alone_in_combat(s: &GameState) -> Vec<ObjectId> {
    let only = |doing_it: fn(&GameObject) -> bool| {
        let mut doing = s.permanents().filter(|o| doing_it(o)).map(|o| o.id);
        doing.next().filter(|_| doing.next().is_none())
    };
    only(GameObject::is_attacking)
        .into_iter()
        .chain(only(GameObject::is_blocking))
        .collect()
}

/// Rules 506.5 / 603.10a: whether permanent `id`, which is leaving the
/// battlefield, was attacking or blocking alone before the first of this
/// group left (or is now, if it wasn't there then).
pub(crate) fn alone_before_departures(s: &GameState, id: ObjectId) -> bool {
    if s.before_departures.characteristics.contains_key(&id) {
        return s.before_departures.alone_in_combat.contains(&id);
    }
    alone_in_combat(s).contains(&id)
}

/// Rule 208.4b: the base power of creature `id`, when it isn't its power.
fn base_power_if_other(s: &GameState, id: ObjectId) -> Option<i32> {
    s.base_power(id).filter(|base| s.power(id) != Some(*base))
}

/// Rules 603.10a / 208.4b: as `goaded_before_departures`, the base power of
/// creature `id`, when it isn't its power.
pub(crate) fn base_power_before_departures(s: &GameState, id: ObjectId) -> Option<i32> {
    if s.before_departures.characteristics.contains_key(&id) {
        return s.before_departures.base_power.get(&id).copied();
    }
    base_power_if_other(s, id)
}

/// Rule 208.4b: as `base_power_if_other`, its base toughness.
fn base_toughness_if_other(s: &GameState, id: ObjectId) -> Option<i32> {
    s.base_toughness(id)
        .filter(|base| s.toughness(id) != Some(*base))
}

/// Rules 603.10a / 208.4b: as `base_power_before_departures`, its base
/// toughness.
pub(crate) fn base_toughness_before_departures(s: &GameState, id: ObjectId) -> Option<i32> {
    if s.before_departures.characteristics.contains_key(&id) {
        return s.before_departures.base_toughness.get(&id).copied();
    }
    base_toughness_if_other(s, id)
}

/// Rule 603.10a: how permanent `id` was just before the current group of
/// simultaneous events began taking permanents off the battlefield, if one
/// has left in this group.
pub(crate) fn as_before_departures(
    s: &GameState,
    id: ObjectId,
) -> Option<Arc<crate::card::CardDefinition>> {
    (s.before_departures.group == Some((s.turn.number, s.history.group)))
        .then(|| s.before_departures.characteristics.get(&id).cloned())
        .flatten()
}

/// Rule 603.10a: the permanents that left the battlefield earlier in the
/// current group of simultaneous events (603.2c), each with its last known
/// information, other than `except` (the one the event just recorded is
/// about).
pub(crate) fn departed_with(
    s: &GameState,
    except: Option<ObjectId>,
) -> Vec<(ObjectId, Arc<crate::event::LastKnown>)> {
    let group = this_group(s);
    departed_among(&group[..group.len().saturating_sub(1)], except)
}

/// Rule 603.10d: who controlled permanent `id` just before the current
/// group of simultaneous events (603.2c) began, if its control changed in
/// this group (all that change at once are recorded: `triggers::fire_together`).
pub(crate) fn controller_before_control_changes(s: &GameState, id: ObjectId) -> Option<PlayerId> {
    this_group(s).iter().find_map(|e| match e {
        GameEvent::ControlChanged { object, from, .. } if *object == id => Some(*from),
        _ => None,
    })
}

/// Rules 614.1 / 603.2c: the permanents that have left the battlefield so
/// far in the current group of simultaneous events, each with its last
/// known information: their replacement effects still apply to the rest
/// of the group ("destroy all creatures" destroys them all at once).
pub(crate) fn departed_in_group(s: &GameState) -> Vec<(ObjectId, Arc<crate::event::LastKnown>)> {
    departed_among(this_group(s), None)
}

/// Rule 603.2c: the events of the current group so far.
pub(crate) fn this_group(s: &GameState) -> &[GameEvent] {
    s.history.this_turn.since(s.history.group_start as usize)
}

/// The permanents that left the battlefield in this turn's events from the
/// `since`th on, each with its last known information.
pub(crate) fn departed_since(
    s: &GameState,
    since: usize,
) -> Vec<(ObjectId, Arc<crate::event::LastKnown>)> {
    departed_among(s.history.this_turn.since(since), None)
}

/// Those of `events` that left the battlefield.
fn departed_among(
    events: &[GameEvent],
    except: Option<ObjectId>,
) -> Vec<(ObjectId, Arc<crate::event::LastKnown>)> {
    let mut out: Vec<(ObjectId, Arc<crate::event::LastKnown>)> = vec![];
    for e in events {
        let (object, lk) = match e {
            GameEvent::ZoneChange {
                object,
                from: Zone::Battlefield,
                last_known: Some(lk),
                ..
            } => (*object, lk),
            _ => continue,
        };
        if Some(object) != except && !out.iter().any(|(o, _)| *o == object) {
            out.push((object, lk.clone()));
        }
    }
    out
}

/// A new turn began: the turn that ended is now "last turn". Before the
/// first turn there was no turn (the mulligans are no turn's events).
pub(crate) fn begin_turn(s: &mut GameState, ended_player: Option<PlayerId>) {
    let ended = s.history.this_turn.end();
    s.history.group_start = 0;
    // `Window::ThisGame`: what is kept all game of the turn that stops
    // being last turn.
    let damage = s.card_table.asks_damage_this_game();
    let upkeeps = s.card_table.asks_upkeeps_this_game();
    let kept: Vec<GameEvent> = s
        .history
        .last_turn
        .iter()
        .filter(|e| {
            e.kind().kept_all_game()
                || (damage && matches!(e, GameEvent::DamageDealt { .. }))
                || (upkeeps
                    && matches!(
                        e,
                        GameEvent::StepBegan {
                            step: crate::turn::Step::Upkeep,
                            ..
                        }
                    ))
        })
        .cloned()
        .collect();
    if !kept.is_empty() {
        Arc::make_mut(&mut s.history.earlier_turns).extend(kept);
    }
    s.history.last_turn = Arc::new(if s.turn.number > 1 { ended } else { vec![] });
    // "Your last turn": that player's most recent turn is the one that
    // ended.
    if let Some(p) = ended_player {
        let events = s.history.last_turn.clone();
        // `Window::YourLastCombat`: a turn without a combat phase (skipped,
        // or ended early) leaves the last one they had.
        if crate::event::ended_combat(&events, p, false).is_some() {
            s.history.last_combat_of.retain(|(q, _)| *q != p);
        } else if let Some(combat) = s
            .history
            .last_turn_of
            .iter()
            .find(|(q, _)| *q == p)
            .and_then(|(_, turn)| crate::event::ended_combat(turn, p, false))
            .map(<[GameEvent]>::to_vec)
        {
            s.history.last_combat_of.retain(|(q, _)| *q != p);
            s.history.last_combat_of.push((p, Arc::new(combat)));
        }
        s.history.last_turn_of.retain(|(q, _)| *q != p);
        s.history.last_turn_of.push((p, events));
    }
    // "Since your last turn" (500.1, 500.7): the turn that ended is part of
    // it for every other player; for the player whose turn it was, nothing
    // before now is.
    let players = s.players.iter().map(|p| p.id).collect::<Vec<_>>();
    for q in players {
        if Some(q) == ended_player {
            s.history.since_turn_of.retain(|(r, _)| *r != q);
            s.history.since_turn_of.push((q, Arc::new(vec![])));
            continue;
        }
        let ended = s.history.last_turn.clone();
        match s.history.since_turn_of.iter_mut().find(|(r, _)| *r == q) {
            Some((_, events)) if events.is_empty() => *events = ended,
            Some((_, events)) => Arc::make_mut(events).extend(ended.iter().cloned()),
            None => s.history.since_turn_of.push((q, ended)),
        }
    }
}

/// Rule 500.1: how many cards each player has in hand as the turn begins
/// (`Amount::HandAsTurnBegan`).
pub(crate) fn hands_as_turn_begins(s: &mut GameState) {
    for p in &mut s.players {
        p.hand_as_turn_began = p.hand.len() as u32;
    }
}

/// Rules 500.1 / 500.7: the active player's turn has begun (after
/// `begin_turn`), an extra turn if one is being taken.
pub(crate) fn turn_began(s: &mut GameState) {
    let event = GameEvent::TurnBegan {
        player: s.turn.active_player,
        extra: s.turn.extra_turn.is_some(),
    };
    record(s, event);
}

/// Rule 603.2: how the event just recorded (the last of this turn's)
/// matches a trigger pattern: empty if it doesn't; otherwise once per
/// matching object for a pattern about objects (`None` for one that
/// isn't).
pub(crate) fn live_hits(
    s: &GameState,
    filter: &EventFilter,
    event: &GameEvent,
    asker: Asker,
) -> Vec<Option<ObjectId>> {
    let index = s.history.this_turn.len().saturating_sub(1);
    hits(s, filter, event, Window::ThisTurn, index, asker, true)
}

/// Rules 603.2c / 603.4: the objects that the events of the current group
/// of simultaneous events so far are about and that match the trigger
/// pattern `filter` (each event matched as when it triggered): "them", for
/// a "whenever one or more ..." ability's intervening "if".
pub(crate) fn group_hits(s: &GameState, filter: &EventFilter, asker: Asker) -> Vec<ObjectId> {
    let start = s.history.group_start as usize;
    let mut out: Vec<ObjectId> = vec![];
    for (i, e) in (start..).zip(this_group(s)) {
        for o in hits(s, filter, e, Window::ThisTurn, i, asker, true)
            .into_iter()
            .flatten()
        {
            if !out.contains(&o) {
                out.push(o);
            }
        }
    }
    out
}

/// The window's events: for `Window::ThisResolution`, those since the
/// asking spell or ability began to resolve (rule 608.2c).
fn events<'a>(s: &'a GameState, window: Window, asker: Asker) -> Cow<'a, [GameEvent]> {
    match window {
        Window::ThisResolution => Cow::Borrowed(match asker.ctx.and_then(|c| c.events_from) {
            Some(from) => s.history.this_turn.since(from as usize),
            None => &[],
        }),
        Window::ThisProcess => Cow::Borrowed(match asker.ctx.and_then(|c| c.process_from) {
            Some(from) => s.history.this_turn.since(from as usize),
            None => &[],
        }),
        Window::ThatPlayersLastTurn => s.history.window(
            window,
            asker
                .ctx
                .and_then(|c| c.that_player)
                .unwrap_or(asker.controller),
        ),
        other => s.history.window(other, asker.controller),
    }
}

/// The sum of `of` over the window's events of this kind, the first `end`
/// events only, each with its place in the window (which `hits` takes).
fn total_before<N: std::iter::Sum>(
    s: &GameState,
    end: usize,
    kind: EventKind,
    window: Window,
    asker: Asker,
    of: impl Fn(usize, &GameEvent) -> N,
) -> N {
    if window == Window::ThisTurn {
        return s.history.this_turn.total_before(end, kind, of);
    }
    let events = events(s, window, asker);
    let first = events[..end.min(events.len())].iter().enumerate();
    let of_kind = first.filter(|(_, e)| e.kind() == kind);
    of_kind.map(|(i, e)| of(i, e)).sum()
}

/// `total_before` over all of them.
fn total<N: std::iter::Sum>(
    s: &GameState,
    kind: EventKind,
    window: Window,
    asker: Asker,
    of: impl Fn(usize, &GameEvent) -> N,
) -> N {
    total_before(s, usize::MAX, kind, window, asker, of)
}

/// Whether `pred` holds of one of the window's events of this kind, the
/// first `end` events only, each with its place in the window.
fn any_before(
    s: &GameState,
    end: usize,
    kind: EventKind,
    window: Window,
    asker: Asker,
    pred: impl Fn(usize, &GameEvent) -> bool,
) -> bool {
    if window == Window::ThisTurn {
        return s.history.this_turn.any_before(end, kind, pred);
    }
    let events = events(s, window, asker);
    let first = events[..end.min(events.len())].iter().enumerate();
    first
        .filter(|(_, e)| e.kind() == kind)
        .any(|(i, e)| pred(i, e))
}

/// Gives `f` the window's events of these kinds, in order, each with its
/// place in the window.
fn in_order(
    s: &GameState,
    kinds: Kinds,
    window: Window,
    asker: Asker,
    mut f: impl FnMut(usize, &GameEvent),
) {
    if window == Window::ThisTurn {
        let of_kinds = s.history.this_turn.any_of(kinds);
        return of_kinds.for_each(|(i, e)| f(i, e));
    }
    let events = events(s, window, asker);
    let of_kinds = events
        .iter()
        .enumerate()
        .filter(|(_, e)| kinds.has(e.kind()));
    of_kinds.for_each(|(i, e)| f(i, e));
}

/// Gives `f` the window's events of this kind, each with its place in the
/// window. What `f` makes of them all mustn't depend on their order.
fn each(
    s: &GameState,
    kind: EventKind,
    window: Window,
    asker: Asker,
    mut f: impl FnMut(usize, &GameEvent),
) {
    if window == Window::ThisTurn {
        let of_kind = s.history.this_turn.each(kind);
        return of_kind.for_each(|(i, e)| f(i, e));
    }
    in_order(s, Kinds::of(kind), window, asker, f);
}

/// The number of matches among the window's events (each matching object
/// of an event about several counts).
pub(crate) fn count(s: &GameState, filter: &EventFilter, window: Window, asker: Asker) -> i32 {
    total(s, filter.kind, window, asker, |i, e| {
        hits(s, filter, e, window, i, asker, false).len() as i32
    })
}

/// How many of the window's events match `filter` with `object` as what
/// the event is about (or, `as_source`, as its source):
/// `Predicate::EventsThisTurn`.
pub(crate) fn count_with(
    s: &GameState,
    filter: &EventFilter,
    window: Window,
    object: ObjectId,
    as_source: bool,
    asker: Asker,
) -> usize {
    total(s, filter.kind, window, asker, |i, e| {
        let found = hits(s, filter, e, window, i, asker, false);
        usize::from(if as_source {
            !found.is_empty() && e.source() == Some(object)
        } else {
            found.contains(&Some(object))
                || (found == [None] && e.is_about(object))
                || found
                    .iter()
                    .flatten()
                    .any(|known| crate::mechanics::meld::cards_of_one_permanent(s, object, *known))
        })
    })
}

/// The objects that some of the window's events are about (or, `as_source`,
/// that are their sources): the only ones `count_with` can count above 0.
pub(crate) fn objects_in(
    s: &GameState,
    window: Window,
    as_source: bool,
    asker: Asker,
) -> Vec<ObjectId> {
    let mut ids: Vec<ObjectId> = events(s, window, asker)
        .iter()
        .flat_map(|e| {
            if as_source {
                e.source().into_iter().collect()
            } else {
                e.objects()
            }
        })
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

/// Rules 700.1 / 400.7: how many different objects play `role` in the
/// window's events matching `filter` (`Amount::CountDistinct`): the
/// sources, or the objects matched (all those the event is about when the
/// pattern asks nothing of them).
pub(crate) fn count_distinct(
    s: &GameState,
    filter: &EventFilter,
    window: Window,
    role: crate::target::EventRole,
    asker: Asker,
) -> i32 {
    let mut found = std::collections::BTreeSet::new();
    each(s, filter.kind, window, asker, |i, e| {
        for id in in_role(s, filter, window, role, asker, i, e) {
            found.insert(id);
        }
    });
    found.len() as i32
}

/// Rules 700.1 / 400.7: the objects playing `role` in the window's events
/// matching `filter`, once each, in the order of the events.
pub(crate) fn with_role(
    s: &GameState,
    filter: &EventFilter,
    window: Window,
    role: crate::target::EventRole,
    asker: Asker,
) -> Vec<ObjectId> {
    let mut found: Vec<ObjectId> = vec![];
    in_order(s, Kinds::of(filter.kind), window, asker, |i, e| {
        for id in in_role(s, filter, window, role, asker, i, e) {
            if !found.contains(&id) {
                found.push(id);
            }
        }
    });
    found
}

/// The greatest total amount of the matching events of one object
/// (`Amount::GreatestSumOfOne`).
pub(crate) fn greatest_sum_of_one(
    s: &GameState,
    filter: &EventFilter,
    window: Window,
    role: crate::target::EventRole,
    asker: Asker,
) -> i32 {
    let mut sums = std::collections::BTreeMap::new();
    each(s, filter.kind, window, asker, |i, e| {
        for id in in_role(s, filter, window, role, asker, i, e) {
            *sums.entry(id).or_insert(0) += e.amount();
        }
    });
    sums.into_values().max().unwrap_or(0)
}

/// Rules 700.1 / 400.7: the objects playing `role` in the event `e` (the
/// window's `i`th) if it matches `filter`.
fn in_role(
    s: &GameState,
    filter: &EventFilter,
    window: Window,
    role: crate::target::EventRole,
    asker: Asker,
    i: usize,
    e: &GameEvent,
) -> Vec<ObjectId> {
    let found = hits(s, filter, e, window, i, asker, false);
    match role {
        _ if found.is_empty() => vec![],
        crate::target::EventRole::Source => e.sources(),
        crate::target::EventRole::Object if found == [None] => e.objects(),
        crate::target::EventRole::Object => found.into_iter().flatten().collect(),
    }
}

/// Rules 120.1 / 700.1: the most damage any one source dealt any one
/// permanent or player in the window
/// (`Amount::GreatestDamageBySourceToRecipient`).
pub(crate) fn greatest_damage_by_source_to_recipient(
    s: &GameState,
    window: Window,
    asker: Asker,
) -> i32 {
    let mut dealt = std::collections::BTreeMap::new();
    each(s, EventKind::DamageDealt, window, asker, |_, e| {
        if let GameEvent::DamageDealt {
            source,
            player,
            object,
            amount,
            ..
        } = e
        {
            *dealt.entry((*source, *player, *object)).or_insert(0) += *amount;
        }
    });
    dealt.into_values().max().unwrap_or(0)
}

/// The total amount of the window's matching events ("the amount of life
/// you gained this turn").
pub(crate) fn sum(s: &GameState, filter: &EventFilter, window: Window, asker: Asker) -> i32 {
    total(s, filter.kind, window, asker, |i, e| {
        if hits(s, filter, e, window, i, asker, false).is_empty() {
            return 0;
        }
        e.amount()
    })
}

/// How many different amounts the window's matching events had ("for each
/// different result", rule 706.4).
pub(crate) fn different_amounts(
    s: &GameState,
    filter: &EventFilter,
    window: Window,
    asker: Asker,
) -> i32 {
    let mut amounts = std::collections::BTreeSet::new();
    each(s, filter.kind, window, asker, |i, e| {
        if !hits(s, filter, e, window, i, asker, false).is_empty() {
            amounts.insert(e.amount());
        }
    });
    amounts.len() as i32
}

/// Rules 120.4b / 120.10: the total excess damage of the window's matching
/// damage events ("that excess damage").
pub(crate) fn sum_excess(s: &GameState, filter: &EventFilter, window: Window, asker: Asker) -> i32 {
    total(s, filter.kind, window, asker, |i, e| match e {
        GameEvent::DamageDealt { excess_amount, .. }
            if !hits(s, filter, e, window, i, asker, false).is_empty() =>
        {
            *excess_amount
        }
        _ => 0,
    })
}

/// Rules 508.1 / 207.2c: the total power, as declared, of the attackers of
/// the window's matching attacks.
pub(crate) fn attackers_power(
    s: &GameState,
    filter: &EventFilter,
    window: Window,
    asker: Asker,
) -> i32 {
    total(s, filter.kind, window, asker, |i, e| match e {
        GameEvent::Attacked { as_declared, .. }
            if !hits(s, filter, e, window, i, asker, false).is_empty() =>
        {
            let powers = as_declared.iter().map(|lk| lk.card.power.unwrap_or(0));
            powers.sum::<i32>()
        }
        _ => 0,
    })
}

/// The characteristics of the objects of the window's matching events, as
/// each event recorded them (a spell as it was cast, a permanent as it last
/// existed, rules 601.2i / 603.10a), else as the object is now or last
/// existed (608.2h).
pub(crate) fn matched_characteristics(
    s: &GameState,
    filter: &EventFilter,
    window: Window,
    asker: Asker,
) -> Vec<Arc<crate::card::CardDefinition>> {
    let mut out = vec![];
    in_order(s, Kinds::of(filter.kind), window, asker, |i, e| {
        let found = hits(s, filter, e, window, i, asker, false);
        if found.is_empty() {
            return;
        }
        for id in found {
            if let Some(lk) = as_recorded(e, id, false, filter.is_leaves_the_battlefield()) {
                out.push(lk.card.clone());
                continue;
            }
            let Some(id) = id else {
                continue;
            };
            let chars = s
                .characteristics_arc(id)
                .or_else(|| s.last_known.get(&id).map(|o| o.card.clone()))
                .or_else(|| moved_as(s, e, id).map(|was| was.card));
            out.extend(chars);
        }
    });
    out
}

/// Rule 205.2a: the card types among the objects of the window's
/// matching events, as each event recorded them, each once, in order.
pub(crate) fn card_types_among(
    s: &GameState,
    filter: &EventFilter,
    window: Window,
    asker: Asker,
) -> Vec<crate::card::CardType> {
    let mut types: Vec<crate::card::CardType> = matched_characteristics(s, filter, window, asker)
        .into_iter()
        .flat_map(|c| c.types.clone())
        .collect();
    types.sort();
    types.dedup();
    types
}

/// Whether any of the window's events matches.
pub(crate) fn happened(s: &GameState, filter: &EventFilter, window: Window, asker: Asker) -> bool {
    any_before(s, usize::MAX, filter.kind, window, asker, |i, e| {
        !hits(s, filter, e, window, i, asker, false).is_empty()
    })
}

/// Whether any of this turn's events after the first `from` matches.
pub(crate) fn happened_from(
    s: &GameState,
    from: usize,
    filter: &EventFilter,
    asker: Asker,
) -> bool {
    (from..)
        .zip(s.history.this_turn.since(from))
        .map(|(i, e)| hits(s, filter, e, Window::ThisTurn, i, asker, false))
        .any(|hits| !hits.is_empty())
}

/// Matches `event` (at `index` in `window`) against `filter`. `live`: it
/// is happening now (a trigger); otherwise it is looked back at.
fn hits(
    s: &GameState,
    filter: &EventFilter,
    event: &GameEvent,
    window: Window,
    index: usize,
    asker: Asker,
    live: bool,
) -> Vec<Option<ObjectId>> {
    use EventPredicate as P;
    use GameEvent as E;
    if event.kind() != filter.kind {
        return vec![];
    }
    let looks_back = filter.is_leaves_the_battlefield();
    // Rule 605.1a: a mana ability's activation only when the filter asks.
    if matches!(
        event,
        E::AbilityActivated {
            mana_ability: true,
            ..
        }
    ) && !filter.when.contains(&P::IncludingManaAbilities)
        && !filter.when.contains(&P::ManaAbility)
    {
        return vec![];
    }
    // Rules 603.2 / 602.2b: an ability is activated once its costs are paid;
    // a permanent sacrificed to pay them is no longer the enchanted or
    // equipped one (Illusionist's Bracers' ruling).
    if live
        && let E::AbilityActivated { source, .. } = event
        && !s.object(*source).is_some_and(|o| o.is_on_battlefield())
        && filter.when.iter().any(|p| match p {
            P::Source(f) | P::Object(f) => f.is_attached_to_by_source(),
            _ => false,
        })
    {
        return vec![];
    }
    let mut object_filter = None;
    let mut nth = None;
    let mut first_group = false;
    let mut latest = false;
    let mut nth_about_object = None;
    let mut attacked_player = None;
    let mut became_blocked = None;
    let mut has_been_blocked = false;
    let mut had_to = false;
    for p in &filter.when {
        let ok = match p {
            P::Object(f) => {
                object_filter = Some(f);
                true
            }
            P::Nth(n) => {
                nth = Some(*n);
                true
            }
            P::FirstGroupThisTurn => {
                first_group = true;
                true
            }
            P::Latest => {
                latest = true;
                true
            }
            P::NthAboutObject(n) => {
                nth_about_object = Some(*n);
                true
            }
            P::Player(who) => event
                .players()
                .iter()
                .any(|p| GameState::who_ok(*who, *p, asker.controller)),
            P::PlayerIs(r) => {
                let wanted = referenced_players(s, asker, *r);
                event.players().iter().any(|p| wanted.contains(p))
            }
            P::Source(f) => match event {
                // Rules 700.1 / 603.10: looking back, damage's source is
                // judged as it dealt the damage.
                E::DamageDealt {
                    source,
                    source_as_dealt: Some(then),
                    ..
                } if !live => targets::matches_characteristics_then(
                    s,
                    f,
                    &then.card,
                    then.controller,
                    then.token,
                    *source,
                    asker,
                ),
                // Rule 608.2h: "an ability of a card in your graveyard"
                // whose cost took the card out of it (scavenge, embalm): as
                // it last existed there.
                E::AbilityActivated { source, .. }
                    if f.zone == FilterZone::Graveyard && s.object(*source).is_none() =>
                {
                    s.as_graveyard_card(*source).is_some_and(|was| {
                        targets::matches_recorded(
                            s,
                            f,
                            &crate::event::LastKnown::new(
                                was.card.clone(),
                                was.controller,
                                was.card.is_token,
                            )
                            .owned_by(was.owner),
                            *source,
                            asker,
                            None,
                            false,
                        )
                    })
                }
                _ => event
                    .sources()
                    .into_iter()
                    .any(|src| object_ok(s, f, event, src, asker, live, None)),
            },
            // Rule 115.7: what changed the targets.
            P::TargetsChangedBy(f) => matches!(event,
                E::TargetsChosen { changed_by: Some(src), .. }
                    if object_ok(s, f, event, *src, asker, live, None)),
            // Rule 713.8: a melded permanent's second card was put into
            // its zone, but no permanent left the battlefield with it: only
            // "from anywhere" sees it.
            P::From(z) => match event {
                GameEvent::ZoneChange {
                    melded_card: true, ..
                } => *z == FilterZone::Any,
                _ => event.zones().0.is_some_and(|zone| zone_in(*z, zone)),
            },
            P::To(z) => event.zones().1.is_some_and(|zone| zone_in(*z, zone)),
            P::Combat(c) => matches!(event,
                E::DamageDealt { combat, .. }
                | E::SourceDealtDamage { combat, .. }
                | E::RecipientDealtDamage { combat, .. } if combat == c),
            P::AmountAtLeast(n) => event.amount() >= *n,
            P::ObjectsAtLeast { filter, n } => {
                event
                    .objects()
                    .into_iter()
                    .filter(|o| object_ok(s, filter, event, *o, asker, live, Some(looks_back)))
                    .count()
                    >= *n as usize
            }
            P::AmountAtMost(n) => event.amount() <= *n,
            P::AmountEven => event.amount() % 2 == 0,
            P::Counter(k) => matches!(event,
                E::CountersPut { counter, .. }
                | E::PlayerCountersPut { counter, .. }
                | E::CountersRemoved { counter, .. }
                | E::PlayerCountersRemoved { counter, .. } if counter == k),
            P::NthCounter(n) => matches!(event,
                E::CountersPut { count, total, .. } | E::PlayerCountersPut { count, total, .. }
                    if total.saturating_sub(*count) < *n && *total >= *n),
            P::LastCounter => matches!(
                event,
                E::CountersRemoved { remaining: 0, .. }
                    | E::PlayerCountersRemoved { remaining: 0, .. }
            ),
            // Rule 706.2: the number showing on the die.
            P::NaturalResult(n) => matches!(event, E::DieRolled { natural, .. } if natural == n),
            P::HighestNaturalResult => {
                matches!(event, E::DieRolled { sides, natural, .. } if natural == sides)
            }
            P::FlipWon(w) => matches!(event, E::CoinsFlipped { won: Some(x), .. } if x == w),
            // Rule 309.4c: the room the marker moved into.
            P::Room(r) => matches!(event, E::RoomEntered { room, .. } if room == r),
            P::Step(step) => matches!(event, E::StepBegan { step: began, .. } if began == step),
            P::LoyaltyAbility => matches!(event, E::AbilityActivated { loyalty: true, .. }),
            P::TapInCost(with) => {
                matches!(event, E::AbilityActivated { tap_cost, .. } if tap_cost == with)
            }
            P::XInCost => {
                matches!(
                    event,
                    E::AbilityActivated {
                        x_in_cost: true,
                        ..
                    }
                )
            }
            P::ManaSpentAtLeast(n) => matches!(event,
                E::AbilityActivated { mana_spent, .. } | E::SpellCast { mana_spent, .. }
                    if mana_spent >= n),
            // Rules 602.2b / 701.21a.
            P::SacrificedToActivate => {
                matches!(event, E::AbilityActivated { sacrificed, .. } if *sacrificed > 0)
            }
            // Rules 602.2b / 119.4.
            P::LifePaidToActivate => {
                matches!(event, E::AbilityActivated { life_paid, .. } if *life_paid > 0)
            }
            // Rule 106.3: each source as it was when the mana was spent.
            P::ManaSpentFrom(f) => {
                let from = match event {
                    E::SpellCast { spell, .. } => s
                        .object(*spell)
                        .or_else(|| s.last_known_object(*spell))
                        .map_or(&[][..], |o| &o.mana_spent_sources),
                    E::AbilityActivated {
                        mana_spent_sources, ..
                    } => mana_spent_sources,
                    _ => &[],
                };
                from.iter().any(|m| {
                    targets::matches_last_known(
                        s,
                        f,
                        &m.as_spent.card,
                        m.as_spent.controller,
                        m.as_spent.token,
                        m.source,
                        asker,
                    )
                })
            }
            P::FinalChapter => matches!(
                event,
                E::AbilityTriggered {
                    final_chapter: true,
                    ..
                }
            ),
            P::KeywordAbility(k) => {
                matches!(event, E::AbilityActivated { keyword: Some(used), .. } if used == k)
            }
            P::ExhaustAbility => matches!(
                event,
                E::AbilityActivated {
                    keyword: Some(crate::ability::ActivatedKeyword::Exhaust),
                    ..
                }
            ),
            P::IncludingManaAbilities => true,
            P::ManaAbility => matches!(
                event,
                E::AbilityActivated {
                    mana_ability: true,
                    ..
                }
            ),
            P::ThisAbility => match event {
                E::AbilityActivated {
                    source,
                    index,
                    identity,
                    ..
                }
                | E::ManaAbilityResolved {
                    source,
                    index,
                    identity,
                    ..
                } if asker.source == Some(*source) => asker.ctx.is_some_and(|c| match identity {
                    Some(_) => c.ability_identity == *identity,
                    // Saved before it was recorded.
                    None => index.is_some() && c.ability_index == *index,
                }),
                _ => false,
            },
            // Rules 120.4d / 120.9.
            P::DealtExactly { amount, player } => matches!(event,
            E::SourceDealtDamage { to, .. } if to.iter().any(|(who, n)| {
                n == amount
                    && player.is_none_or(|wanted| {
                        matches!(who, crate::target::Target::Player(p)
                            if GameState::who_ok(wanted, *p, asker.controller))
                    })
            })),
            P::Excess => match event {
                E::DamageDealt { excess, .. } => *excess,
                // Rule 120.10: by its sources together.
                E::RecipientDealtDamage { excess_amount, .. } => *excess_amount > 0,
                _ => false,
            },
            P::TargetedByAbility(ability) => matches!(event,
                E::Targeted { by_ability, .. } | E::PlayerTargeted { by_ability, .. }
                    if by_ability == ability),
            P::TargetedByActivatedAbility => matches!(
                event,
                E::Targeted {
                    by_activated: true,
                    ..
                } | E::PlayerTargeted {
                    by_activated: true,
                    ..
                }
            ),
            // Rule 115.1: as it was when it became the target.
            P::TargetedCreatureOf(who) => cast_or_activated(event).is_some_and(|by| {
                became_target(s, window, asker, index, by, |e| {
                    matches!(e, E::Targeted { creature_of: Some(p), .. }
                        if GameState::who_ok(*who, *p, asker.controller))
                })
            }),
            // Rule 115.9c.
            P::TargetsOnlyIt => match event {
                E::Targeted { object: it, by, .. } => {
                    targets::targets_only(s, *by, crate::target::Target::Object(*it))
                }
                E::PlayerTargeted { target: it, by, .. } => {
                    targets::targets_only(s, *by, crate::target::Target::Player(*it))
                }
                _ => false,
            },
            P::TargetIsPlayer => matches!(event, E::PlayerTargeted { .. }),
            // Rule 113.7a: the targeting ability's source, as it is now or
            // last existed.
            P::AbilitySource(f) => match event {
                E::Targeted {
                    ability_source: Some(src),
                    ..
                }
                | E::PlayerTargeted {
                    ability_source: Some(src),
                    ..
                } => object_ok(s, f, event, *src, asker, live, None),
                _ => false,
            },
            P::ControlledThen(who) => match event {
                E::CountersPut {
                    controller: Some(c),
                    ..
                }
                | E::Entered {
                    controller: Some(c),
                    ..
                } => GameState::who_ok(*who, *c, asker.controller),
                // Rule 110.2: the damaged permanent's controller as the
                // damage was dealt (an older save: as it is now or last
                // existed).
                E::DamageDealt {
                    object: Some(object),
                    object_controller,
                    ..
                } => object_controller
                    .or_else(|| s.last_known_object(*object).map(|o| o.controller))
                    .is_some_and(|c| GameState::who_ok(*who, c, asker.controller)),
                _ => false,
            },
            // Rules 108.4 / 110.2: the source's controller as it dealt the
            // damage (an older save: as it is now or last existed).
            P::SourceControlledThen(who) => match event {
                E::DamageDealt {
                    source,
                    source_controller,
                    ..
                } => source_controller
                    .or_else(|| s.last_known_object(*source).map(|o| o.controller))
                    .is_some_and(|c| GameState::who_ok(*who, c, asker.controller)),
                _ => false,
            },
            P::BackupAbility => matches!(
                event,
                E::Targeted {
                    by_backup: true,
                    ..
                }
            ),
            P::CauseControlledBy(who) => matches!(event,
                E::ZoneChange { cause: Some(c), .. }
                    | E::Destroyed { cause: Some(c), .. }
                    | E::Discarded { cause: Some(c), .. }
                    | E::LifeLost { cause: Some(c), .. }
                    | E::Shuffled { cause: Some(c), .. }
                    | E::Tapped { cause: Some(c), .. }
                    if GameState::who_ok(*who, *c, asker.controller)),
            P::PreviousController(who) => matches!(event,
                E::ControlChanged { from, .. }
                    if GameState::who_ok(*who, *from, asker.controller)),
            // Rule 122.6: the player who got the counters.
            P::CountersOnPlayer(who) => matches!(event,
                E::PlayerCountersPut { player, .. } | E::PlayerCountersRemoved { player, .. }
                    if GameState::who_ok(*who, *player, asker.controller)),
            P::TargetPlayer(who) => matches!(event,
                E::PlayerTargeted { target, .. }
                    if GameState::who_ok(*who, *target, asker.controller)),
            P::CausedBy { kind, about_source } => matches!(event,
                E::AbilityTriggered { cause: Some(c), cause_about_source, .. }
                    if c == kind && (!about_source || *cause_about_source)),
            P::ExtraTurn => matches!(event, E::TurnBegan { extra: true, .. }),
            P::FirstInDrawStep => match event {
                E::Drew { player, .. } => {
                    let kinds = Kinds::of(EventKind::StepBegan).with(Kinds::of(EventKind::Drew));
                    // Whether no card was drawn yet in a draw step of theirs.
                    let mut first = false;
                    in_order(s, kinds, window, asker, |i, e| match e {
                        _ if i >= index => {}
                        E::StepBegan { step, player: p } => {
                            first = *step == crate::turn::Step::Draw && p == player;
                        }
                        E::Drew { player: p, .. } if p == player => first = false,
                        _ => {}
                    });
                    first
                }
                _ => false,
            },
            P::Resolved => matches!(event, E::ZoneChange { resolved: true, .. }),
            P::BySacrifice => matches!(
                event,
                E::ZoneChange {
                    sacrificed: true,
                    ..
                }
            ),
            P::BySurveil => matches!(
                event,
                E::ZoneChange {
                    surveilled: true,
                    ..
                }
            ),
            P::PutBy(who) => matches!(event,
                E::Entered { put_by: Some(p), .. }
                    if GameState::who_ok(*who, *p, asker.controller)),
            P::EnteredFaceDown => matches!(
                event,
                E::Entered {
                    face_down: true,
                    ..
                }
            ),
            // Rule 702.119c: a sacrifice matches by the alternative cost
            // it paid while its spell was being cast.
            P::AlternativeCostPaid(a) => matches!(event,
                E::SpellCast { alternative: Some(paid), .. }
                | E::Sacrificed { paying_for: Some(paid), .. } if paid == a),
            // Rule 700.14: the caster's mana spent on spells this turn
            // before this one was below N, and with it is N or more.
            P::Expend(n) => match event {
                E::SpellCast {
                    caster, mana_spent, ..
                } => {
                    let spent = |_, e: &GameEvent| match e {
                        E::SpellCast {
                            caster: c,
                            mana_spent,
                            ..
                        } if c == caster => *mana_spent,
                        _ => 0,
                    };
                    let before: u32 =
                        total_before(s, index, EventKind::SpellCast, window, asker, spent);
                    before < *n && before + mana_spent >= *n
                }
                _ => false,
            },
            P::Bending(b) => matches!(event, E::Bent { bending, .. } if bending == b),
            P::OwnLibrary => matches!(event, E::Searched { player, owner } if player == owner),
            // Rule 701.44a: the card revealed.
            P::ExploredLand(l) => matches!(event,
                E::Explored { revealed: Some(_), land, .. } if land == l),
            // Rule 709.5h: that door was unlocked.
            P::Door(half) => matches!(event, E::DoorUnlocked { door, .. } if door == half),
            // Resolved by `CardDefinition::room`; outside a Room, no door.
            P::ThisDoor => false,
            // The event doesn't match the predicate on its own (rule 700.4:
            // "without dying").
            P::Not(inner) => {
                let alone = EventFilter {
                    kind: filter.kind,
                    when: vec![(**inner).clone()],
                };
                hits(s, &alone, event, window, index, asker, live).is_empty()
            }
            // Rule 702.167a: moved while that player paid a craft
            // ability's costs.
            P::WhileCrafting(who) => matches!(
                event,
                E::ZoneChange { crafting: Some(p), .. }
                    if GameState::who_ok(*who, *p, asker.controller)
            ),
            // Rules 508.1b / 506.2: a player, or a planeswalker by its
            // controller as it was attacked.
            // Rules 702.110b / 603.10a: the sacrificed creature as it last
            // existed.
            P::ExploitedCreature(f) => match event {
                E::Exploited {
                    sacrificed,
                    last_known,
                    ..
                } => targets::matches_characteristics_then(
                    s,
                    f,
                    &last_known.card,
                    last_known.controller,
                    last_known.token,
                    *sacrificed,
                    asker,
                ),
                _ => false,
            },
            P::PlayedExiledWithSource => {
                let played = match event {
                    E::SpellCast { spell, .. } => Some(*spell),
                    E::LandPlayed { land, .. } => Some(*land),
                    _ => None,
                };
                // Rule 400.7: a spell that has since resolved is judged as it last
                // existed.
                let played = played.and_then(|p| s.last_known_object(p));
                let source = asker
                    .source
                    .and_then(|src| s.object(src).or_else(|| s.last_known_object(src)));
                match (played, source) {
                    (Some(o), Some(src)) => src.exiled_with.iter().any(|was| o.came_from(*was)),
                    _ => false,
                }
            }
            P::PlayedBySourcesPermission => match event {
                E::SpellCast { permitted_by, .. } | E::LandPlayed { permitted_by, .. } => {
                    permitted_by.is_some() && *permitted_by == asker.source
                }
                _ => false,
            },
            P::ObjectAttackedPlayer(r) => {
                attacked_player = Some(*r);
                matches!(event, E::Attacked { .. })
            }
            P::HadToAttack => {
                had_to = true;
                matches!(event, E::Attacked { .. })
            }
            P::AttackedPlayerOrTheirPlaneswalker(who) => match event {
                E::Attacked {
                    targets, defenders, ..
                } => targets.iter().enumerate().any(|(i, t)| match t {
                    crate::object::AttackTarget::Player(p) => {
                        GameState::who_ok(*who, *p, asker.controller)
                    }
                    crate::object::AttackTarget::Planeswalker(_) => defenders
                        .get(i)
                        .is_some_and(|p| GameState::who_ok(*who, *p, asker.controller)),
                    crate::object::AttackTarget::Battle(_)
                    | crate::object::AttackTarget::Nothing { .. } => false,
                }),
                _ => false,
            },
            // Rule 508.1b: what the attackers were declared attacking.
            P::AttackedObject(f) => match event {
                E::Attacked { targets, .. } => targets.iter().any(|t| match t {
                    crate::object::AttackTarget::Planeswalker(id)
                    | crate::object::AttackTarget::Battle(id) => {
                        targets::object_matches(s, f, *id, asker)
                    }
                    crate::object::AttackTarget::Player(_)
                    | crate::object::AttackTarget::Nothing { .. } => false,
                }),
                _ => false,
            },
            // Rule 509.3c: which attackers is worked out below.
            P::BecameBlocked(f) => {
                became_blocked = Some((f, None));
                true
            }
            P::BecameBlockedByAtLeast(f, n) => {
                became_blocked = Some((f, Some(*n as usize)));
                true
            }
            // Rule 509.1g.
            // Rule 509.1h: blocked by a creature or by an effect.
            P::BlockedCreature(f) => match event {
                E::Blocks {
                    blocks,
                    newly_blocked,
                    ..
                } => {
                    has_been_blocked = true;
                    blocks
                        .iter()
                        .map(|(_, a)| a)
                        .chain(newly_blocked)
                        .any(|a| targets::matches_now_or_last_known(s, f, *a, asker))
                }
                _ => false,
            },
            // Rule 508.1f.
            P::TappedAttacking => matches!(
                event,
                E::Tapped {
                    attacking: true,
                    ..
                }
            ),
            // Rules 701.43d / 607.2h.
            P::ExertedAsItAttacks => matches!(
                event,
                E::Exerted {
                    as_it_attacks: true,
                    ..
                }
            ),
            // Rule 119.4.
            P::LifePaid => matches!(event, E::LifeLost { paid: true, .. }),
            P::TappedToPay(costs) => matches!(
                event,
                E::Tapped { paid_for: Some(cost), .. } if costs.contains(cost)
            ),
            // Rule 702.122c.
            P::TappedForCostOf(f) => match event {
                E::Tapped {
                    cost_of: Some(of), ..
                } => targets::matches_now_or_last_known(s, f, *of, asker),
                _ => false,
            },
            P::Targets { objects, players } => cast_or_activated(event).is_some_and(|by| {
                had_target(s, window, asker, index, by, |t| match t {
                    crate::target::Target::Object(o) => objects
                        .as_ref()
                        .is_some_and(|f| object_ok(s, f, event, o, asker, live, None)),
                    crate::target::Target::Player(p) => {
                        players.is_some_and(|who| GameState::who_ok(who, p, asker.controller))
                    }
                    crate::target::Target::Unchosen => false,
                })
            }),
            // Rules 120.3 / 603.10a: the damaged creature's toughness then.
            P::AmountEqualsToughness => matches!(event,
                E::DamageDealt { object: Some(o), amount, .. }
                    if s.last_known_toughness(*o) == Some(*amount)),
            // Rule 115.1: the object is one of the source's targets, as
            // chosen: while it's on the stack or resolving, else as the
            // events recorded them.
            P::ObjectIsSourceTarget => match (event.objects().first(), event.source()) {
                (Some(&object), Some(source)) => {
                    let wanted = crate::target::Target::Object(object);
                    match s.chosen_targets_of(source, false) {
                        Some(targets) => targets.contains(&wanted),
                        None => had_target(s, window, asker, index, source, |t| t == wanted),
                    }
                }
                _ => false,
            },
            // Rule 202.3: the permanent's and the source's mana values.
            // Rules 601.2i / 702.40a: before that spell became cast.
            P::CastBefore(it) => {
                let spells = match asker.ctx {
                    Some(ctx) => crate::engine::resolve::object_ids(s, ctx, it),
                    None => asker.source.into_iter().collect(),
                };
                let mut at = None;
                in_order(s, Kinds::of(EventKind::SpellCast), window, asker, |i, e| {
                    let one = matches!(e, E::SpellCast { spell, .. } if spells.contains(spell));
                    if one && at.is_none() {
                        at = Some(i);
                    }
                });
                at.is_some_and(|at| index < at)
            }
            P::ManaValueAtMostSources => {
                let object = event.objects().first().copied();
                match (
                    object.and_then(|o| mana_value(s, o)),
                    event.source().and_then(|o| mana_value(s, o)),
                ) {
                    (Some(object), Some(source)) => object <= source,
                    _ => false,
                }
            }
        };
        if !ok {
            return vec![];
        }
    }
    let found: Vec<Option<ObjectId>> = match object_filter {
        None => vec![None],
        Some(f) => event
            .objects()
            .into_iter()
            .filter(|o| object_ok(s, f, event, *o, asker, live, Some(looks_back)))
            .map(Some)
            .collect(),
    };
    // Rule 508.1d: the attackers a requirement to attack applied to.
    let found = match event {
        E::Attacked { had_to_attack, .. } if had_to => {
            let mut those: Vec<Option<ObjectId>> =
                had_to_attack.iter().copied().map(Some).collect();
            if object_filter.is_some() {
                those.retain(|o| found.contains(o));
            }
            those
        }
        _ => found,
    };
    // Rule 508.1b: each attacker with the player it was declared attacking.
    let found = match (attacked_player, event) {
        (
            Some(r),
            E::Attacked {
                attackers, targets, ..
            },
        ) => {
            let wanted = referenced_players(s, asker, r);
            let attacked = |o: ObjectId| {
                attackers
                    .iter()
                    .position(|a| *a == o)
                    .and_then(|i| targets.get(i))
                    .is_some_and(|t| {
                        matches!(t, crate::object::AttackTarget::Player(p) if wanted.contains(p))
                    })
            };
            if found == [None] {
                if attackers.iter().any(|a| attacked(*a)) {
                    found
                } else {
                    vec![]
                }
            } else {
                found
                    .into_iter()
                    .filter(|o| o.is_some_and(attacked))
                    .collect()
            }
        }
        _ => found,
    };
    // Rule 509.4: a creature put onto the battlefield blocking never
    // "blocked", though the attacker became blocked.
    if became_blocked.is_none()
        && !has_been_blocked
        && let E::Blocks {
            declared: false, ..
        } = event
    {
        return vec![];
    }
    let found = match (became_blocked, event) {
        (
            Some((f, at_least)),
            E::Blocks {
                blocks,
                newly_blocked,
                ..
            },
        ) => {
            let became: Vec<ObjectId> = match at_least {
                // Rule 509.3c: the attackers that were unblocked until this
                // event.
                None => newly_blocked.clone(),
                // Rule 509.3e: those with that many blockers now, and fewer
                // until this event.
                Some(n) => {
                    let mut attackers: Vec<ObjectId> = vec![];
                    for (_, a) in blocks {
                        if !attackers.contains(a) {
                            attackers.push(*a);
                        }
                    }
                    attackers.retain(|a| {
                        let now = s.permanents().filter(|o| o.blocking.contains(a)).count();
                        let added = blocks.iter().filter(|(_, to)| to == a).count();
                        now >= n && now.saturating_sub(added) < n
                    });
                    attackers
                }
            };
            let attackers: Vec<Option<ObjectId>> = became
                .iter()
                .filter(|a| targets::matches_now_or_last_known(s, f, **a, asker))
                .map(|a| Some(*a))
                .collect();
            if found == [None] || attackers.is_empty() {
                attackers
            } else {
                found
            }
        }
        (Some(_), _) => vec![],
        (None, _) => found,
    };
    if found.is_empty() {
        return found;
    }
    if let Some(n) = nth {
        // The Nth such event this turn for the same player, this one
        // included (looked back at like the others).
        let player = event.players().first().copied();
        let rest = EventFilter {
            kind: filter.kind,
            when: filter
                .when
                .iter()
                .filter(|p| !matches!(p, P::Nth(_)))
                .cloned()
                .collect(),
        };
        let count: u32 = total_before(s, index + 1, filter.kind, window, asker, |i, other| {
            u32::from(
                other.players().first().copied() == player
                    && !hits(s, &rest, other, window, i, asker, false).is_empty(),
            )
        });
        if count != n {
            return vec![];
        }
    }
    if latest {
        // Rule 601.2i: no event after it in the window matches the rest.
        let rest = EventFilter {
            kind: filter.kind,
            when: filter
                .when
                .iter()
                .filter(|p| !matches!(p, P::Latest))
                .cloned()
                .collect(),
        };
        let mut later = false;
        in_order(s, Kinds::of(filter.kind), window, asker, |i, other| {
            later =
                later || (i > index && !hits(s, &rest, other, window, i, asker, false).is_empty());
        });
        if later {
            return vec![];
        }
    }
    if first_group {
        // Rule 603.2c: no such event for the same player before the group
        // this one belongs to (the group being recorded, when live).
        let player = event.players().first().copied();
        let rest = EventFilter {
            kind: filter.kind,
            when: filter
                .when
                .iter()
                .filter(|p| !matches!(p, P::FirstGroupThisTurn))
                .cloned()
                .collect(),
        };
        let start = if live {
            (s.history.group_start as usize).min(index)
        } else {
            index
        };
        let earlier = any_before(s, start, filter.kind, window, asker, |i, other| {
            other.players().first().copied() == player
                && !hits(s, &rest, other, window, i, asker, false).is_empty()
        });
        if earlier {
            return vec![];
        }
    }
    if let Some(n) = nth_about_object {
        // Rules 603.2 / 700.1: for each object it's about, the Nth such
        // event this turn about that object, this one included.
        let rest = EventFilter {
            kind: filter.kind,
            when: filter
                .when
                .iter()
                .filter(|p| !matches!(p, P::NthAboutObject(_)))
                .cloned()
                .collect(),
        };
        let about = |other: &GameEvent, i: usize, o: ObjectId| {
            let found = hits(s, &rest, other, window, i, asker, false);
            found.contains(&Some(o)) || (found == [None] && other.is_about(o))
        };
        let nth_for = |o: ObjectId| {
            let one = |i, other: &GameEvent| u32::from(about(other, i, o));
            total_before(s, index + 1, filter.kind, window, asker, one) == n
        };
        return if found == [None] {
            if event.objects().into_iter().any(nth_for) {
                found
            } else {
                vec![]
            }
        } else {
            found
                .into_iter()
                .filter(|o| o.is_some_and(nth_for))
                .collect()
        };
    }
    found
}

/// Does object `id`, which `event` is about (`about_object`: whether the
/// condition is about leaving the battlefield) or is the source of, match
/// the filter?
fn object_ok(
    s: &GameState,
    filter: &ObjectFilter,
    event: &GameEvent,
    id: ObjectId,
    asker: Asker,
    live: bool,
    about_object: Option<bool>,
) -> bool {
    // Rules 603.10a / 608.2h: an event that looks back in time (an object
    // leaving the battlefield or a graveyard, a sacrifice) is judged by the
    // object as it was before the event; looking back later, any other
    // recorded event too (a spell as it was cast, a permanent as it
    // entered). A zone change that doesn't look back is about the object in
    // the zone it went to (below).
    if let Some(looks_back) = about_object
        && let Some(was) = as_recorded(event, Some(id), live, looks_back)
    {
        // Rule 601.2a: a spell cast is judged with the zone it was cast
        // from ("cast from anywhere other than your hand").
        let casting_from = match event {
            GameEvent::SpellCast { from, .. } => Some(*from),
            _ => None,
        };
        let left_battlefield =
            !matches!(event, GameEvent::ZoneChange { .. }) || event.left_battlefield();
        return targets::matches_recorded(
            s,
            filter,
            was,
            id,
            asker,
            casting_from,
            left_battlefield,
        );
    }
    // Rule 700.11: a descent is about the card in the graveyard, whatever it
    // was on the battlefield ("a creature card was put into your graveyard
    // from anywhere this turn"), or as it last existed there (608.2h).
    if about_object.is_some()
        && matches!(event, GameEvent::Descended { .. })
        && let Some(o) = s.as_graveyard_card(id)
    {
        if s.object(id).is_some() {
            return targets::matches_ignoring_zone(s, filter, id, asker);
        }
        let was = crate::event::LastKnown::new(o.card.clone(), o.controller, o.card.is_token)
            .owned_by(o.owner);
        return targets::matches_recorded(s, filter, &was, id, asker, None, false);
    }
    if about_object.is_some() && event.moved_object() {
        // Where it went is the event's business (its zones), not the
        // filter's: the object as it is there now; rule 608.2h: if it has
        // moved on since, as it last existed there, else (a hidden zone
        // keeps no such record) as it was recorded when it moved.
        if s.object(id).is_some() {
            return targets::matches_ignoring_zone(s, filter, id, asker);
        }
        if s.last_known.contains_key(&id) {
            let mut anywhere = filter.clone();
            anywhere.zone = FilterZone::Any;
            return targets::matches_now_or_last_known(s, &anywhere, id, asker);
        }
        return moved_as(s, event, id)
            .is_some_and(|was| targets::matches_recorded(s, filter, &was, id, asker, None, false));
    }
    if live && s.object(id).is_some() {
        // Rules 603.6b / 611.3c: as it is now, with every continuous effect
        // that applies to it (a permanent that just entered, with those
        // that apply to it on the battlefield).
        targets::object_matches(s, filter, id, asker)
    } else {
        // Rules 608.2h / 701.44c / 701.50b: looking back, or an object that
        // had already left before the event (a permanent exploring or
        // conniving by its last known information): as it last existed.
        targets::matches_now_or_last_known(s, filter, id, asker)
    }
}

/// Rules 603.10a / 608.2h: the record an event is judged by, when it is
/// judged as recorded: a zone change that looks back in time
/// (`GameEvent::looks_back`); any other event with a record when it left
/// the battlefield or is looked back at (`live` false: a spell as it was
/// cast, a permanent as it entered).
fn as_recorded(
    event: &GameEvent,
    id: Option<ObjectId>,
    live: bool,
    leaves_battlefield: bool,
) -> Option<&crate::event::LastKnown> {
    let was = match id {
        Some(id) => event.record_of(id)?,
        None => event.last_known()?,
    };
    let judged_so = match event {
        // Rules 603.6c / 603.10: "put into a graveyard from anywhere" isn't a
        // leaves-the-battlefield condition, even of a permanent: it's about
        // the card in the graveyard. So is exile; a hand or library is not.
        GameEvent::ZoneChange { to, .. } if event.left_battlefield() => {
            leaves_battlefield || matches!(to, Zone::Hand(_) | Zone::Library(_))
        }
        GameEvent::ZoneChange { .. } => event.looks_back(),
        _ => event.left_battlefield() || !live,
    };
    judged_so.then_some(was)
}

/// Rule 608.2h: how `id`, which `event` is about and which has left the
/// zone it was put in without a record of it there (a hand or library),
/// last existed: as the zone change that made it was recorded (the card
/// it was before it moved, rule 400.7), or this event's own record.
fn moved_as(s: &GameState, event: &GameEvent, id: ObjectId) -> Option<crate::event::LastKnown> {
    let moves = EventKind::ZoneChange;
    let made = s.history.this_turn.find_last(moves, |e| match e {
        GameEvent::ZoneChange {
            object,
            last_known: Some(was),
            ..
        } if *object == id => Some(&**was),
        _ => None,
    });
    made.or_else(|| event.last_known()).cloned()
}

/// The spell cast or the ability activated (on the stack) by the event.
fn cast_or_activated(event: &GameEvent) -> Option<ObjectId> {
    match event {
        GameEvent::SpellCast { spell, .. } => Some(*spell),
        GameEvent::AbilityActivated { ability, .. } => *ability,
        _ => None,
    }
}

/// Rule 115.1: whether `pred` holds of one of the events of something
/// becoming a target of the spell or ability `by` as it was cast, activated
/// or put on the stack (`GameEvent::Targeted`): before the event at `index`
/// (a target changed later isn't one it was cast or activated with).
fn became_target(
    s: &GameState,
    window: Window,
    asker: Asker,
    index: usize,
    by: ObjectId,
    pred: impl Fn(&GameEvent) -> bool,
) -> bool {
    let of_it = |e: &GameEvent| {
        matches!(e, GameEvent::Targeted { by: b, .. } | GameEvent::PlayerTargeted { by: b, .. }
            if *b == by)
    };
    // Both events are of this kind.
    let kind = EventKind::Targeted;
    any_before(s, index, kind, window, asker, |_, e| of_it(e) && pred(e))
}

/// Rule 115.1: whether `pred` holds of one of the targets the spell or
/// ability `by` had as it was cast, activated or put on the stack.
fn had_target(
    s: &GameState,
    window: Window,
    asker: Asker,
    index: usize,
    by: ObjectId,
    pred: impl Fn(Target) -> bool,
) -> bool {
    became_target(s, window, asker, index, by, |e| match e {
        GameEvent::Targeted { object, .. } => pred(Target::Object(*object)),
        GameEvent::PlayerTargeted { target, .. } => pred(Target::Player(*target)),
        _ => false,
    })
}

/// Rule 202.3: an object's mana value, as it is now or as it last existed.
fn mana_value(s: &GameState, id: ObjectId) -> Option<u32> {
    s.mana_value(id)
        .or_else(|| s.last_known.get(&id).map(|o| o.mana_value_as(&o.card)))
}

/// The players a `PlayerRef` names for the asker: through the resolving
/// spell or ability's context if there is one, else (a trigger event, rule
/// 603.2) for its controller and source alone, so references to targets
/// name no one.
fn referenced_players(s: &GameState, asker: Asker, r: crate::effect::PlayerRef) -> Vec<PlayerId> {
    match (asker.ctx, asker.source) {
        (Some(ctx), _) => crate::engine::resolve::players(s, ctx, r),
        (None, Some(source)) => {
            let mut ctx = ResolutionContext::new(asker.controller, source);
            ctx.granted_by = asker.granter;
            crate::engine::resolve::players(s, &ctx, r)
        }
        (None, None) if r == crate::effect::PlayerRef::Controller => vec![asker.controller],
        (None, None) => vec![],
    }
}

/// Whether a zone is the one a filter zone names.
pub(crate) fn zone_in(filter: FilterZone, zone: Zone) -> bool {
    matches!(
        (filter, zone),
        (FilterZone::Any, _)
            | (FilterZone::Library, Zone::Library(_))
            | (FilterZone::Hand, Zone::Hand(_))
            | (FilterZone::Battlefield, Zone::Battlefield)
            | (FilterZone::Graveyard, Zone::Graveyard(_))
            | (FilterZone::Stack, Zone::Stack)
            | (FilterZone::Exile, Zone::Exile)
            | (FilterZone::Command, Zone::Command)
    )
}
