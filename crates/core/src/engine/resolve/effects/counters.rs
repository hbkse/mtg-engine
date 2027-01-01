//! Counters on objects and players.

use super::super::Progress;
use super::super::context::{amount, matching, object_ids, objects, objects_as_known, players};
use super::{
    count_modifying_effects, counters_held, modified_counter_count, move_chosen_counters,
    move_counters, put_counters, remove_counters, remove_counters_from, still_what_it_was,
};
use crate::ability::ProposedEvent;
use crate::effect::{Amount, Effect, Objects};
use crate::engine::ask::{Shown, ask, option_of};
use crate::engine::asker::Asker;
use crate::engine::{targets, triggers};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::{Decision, EffectChoice, GameState, ResolutionContext};
use crate::target::{ObjectFilter, Target};
use std::collections::VecDeque;

/// Follows one of the instructions `super::step` sends here.
pub(super) fn follow(
    s: &mut GameState,
    effect: &Effect,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    match effect {
        Effect::DistributeCounters {
            among,
            counter,
            count,
        } => {
            let n = amount(s, ctx, count).max(0) as u32;
            let candidates = matching(s, ctx, among);
            match candidates.as_slice() {
                _ if n == 0 => ctx.last_chosen = vec![],
                [] => ctx.last_chosen = vec![],
                // Only one way to divide them.
                [only] => {
                    crate::engine::resolve::put_counters(s, *only, counter, n, ctx.controller);
                    ctx.last_chosen = vec![*only];
                }
                _ => {
                    return Progress::Pause {
                        player: ctx.chooser.unwrap_or(ctx.controller),
                        choice: EffectChoice::DistributeCounters {
                            candidates,
                            counter: counter.clone(),
                            count: n,
                            wanted: ctx.wanted(s, among, ctx.controller),
                        },
                    };
                }
            }
        }
        Effect::PutCounters { on, counter, count } => {
            // Rule 608.2h: the number is determined once, before any counter
            // is put (per listing of an object, `Amount::Listings`).
            // "For each creature ... equal to the difference": the number
            // for each object, with it as `Objects::Affected`.
            let affected = ctx.affected;
            let mut onto = objects(s, ctx, on);
            onto.retain(|(id, _)| !matches!(on, Objects::This) || still_what_it_was(s, ctx, *id));
            let each: Vec<(ObjectId, u32)> = onto
                .into_iter()
                .map(|(id, listings)| {
                    ctx.listings = listings;
                    ctx.affected = Some(id);
                    (id, amount(s, ctx, count).max(0) as u32)
                })
                .collect();
            ctx.listings = 1;
            ctx.affected = affected;
            // Rule 603.12: "when you do" / "that many": the counters
            // actually put (none on an object that's gone or can't have
            // them).
            let mut put = 0;
            // Rules 122.6 / 608.2c: put by the player performing it.
            let by = ctx.performer.unwrap_or(ctx.controller);
            ctx.last_put_on.clear();
            for (id, n) in each {
                let on_it = put_counters(s, id, counter, n, by);
                ctx.last_put_on
                    .extend(std::iter::repeat_n(id, on_it as usize));
                put += on_it;
            }
            ctx.last_count = Some(put as i32);
        }
        Effect::PutThoseCounters { on } => {
            // Rules 122.6 / 608.2c: put by the player performing it.
            let by = ctx.performer.unwrap_or(ctx.controller);
            for id in object_ids(s, ctx, on) {
                // Rule 400.7: "on this creature" can't find a source that
                // has changed zones since (a new object).
                if matches!(on, Objects::This) && id != ctx.source {
                    continue;
                }
                for (kind, n) in &ctx.event_counters {
                    put_counters(s, id, kind, *n, by);
                }
            }
        }
        Effect::PutItsCounters { from, on } => {
            // Rule 122.8: not a move: the same number of each kind the
            // first object had as it last existed goes on the others.
            let Some(src) = objects_as_known(s, ctx, from).first().copied() else {
                return Progress::Continue;
            };
            let counters: Vec<(CounterKind, u32)> = s
                .last_known_object(src)
                .map(|o| o.counters.iter().map(|(k, n)| (k.clone(), *n)).collect())
                .unwrap_or_default();
            // Rules 122.6 / 608.2c: put by the player performing it.
            let by = ctx.performer.unwrap_or(ctx.controller);
            for id in object_ids(s, ctx, on) {
                for (kind, n) in &counters {
                    if *n > 0 {
                        put_counters(s, id, kind, *n, by);
                    }
                }
            }
        }
        // Rules 122.5 / 608.2d: "move a counter" of any kind: the kind is
        // chosen among those on the first object that can move.
        Effect::MoveCounters {
            from,
            to,
            counter: None,
            count,
        } => {
            let Some(dest) = object_ids(s, ctx, to).first().copied() else {
                return Progress::Continue;
            };
            let Some(id) = object_ids(s, ctx, from).first().copied() else {
                return Progress::Continue;
            };
            if id == dest {
                return Progress::Continue;
            }
            let kinds: Vec<CounterKind> = s
                .removable_counters(id)
                .into_iter()
                .map(|(k, _)| k)
                .filter(|k| !s.cant_have_counters(dest, k))
                .collect();
            let with = |kind: CounterKind| Effect::MoveCounters {
                from: from.clone(),
                to: to.clone(),
                counter: Some(kind),
                count: count.clone(),
            };
            match kinds.as_slice() {
                [] => {}
                [kind] => queue.push_front(with(kind.clone())),
                _ => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::CounterKind {
                            object: id,
                            options: kinds,
                            onto: Some(dest),
                            moving: Some(Box::new(effect.clone())),
                            optional: false,
                        },
                    };
                }
            }
        }
        Effect::MoveCounters {
            from,
            to,
            counter: Some(counter),
            count,
        } => {
            let Some(dest) = object_ids(s, ctx, to).first().copied() else {
                return Progress::Continue;
            };
            let most = count.as_ref().map(|c| amount(s, ctx, c).max(0) as u32);
            for id in object_ids(s, ctx, from) {
                let has = s.object(id).map_or(0, |o| o.counter(counter));
                let n = most.map_or(has, |m| m.min(has));
                move_counters(s, id, dest, counter, n, ctx.controller);
            }
        }
        Effect::MoveAllCounters { from, to } => {
            let Some(dest) = object_ids(s, ctx, to).first().copied() else {
                return Progress::Continue;
            };
            for id in object_ids(s, ctx, from) {
                for (counter, n) in s.removable_counters(id) {
                    move_counters(s, id, dest, &counter, n, ctx.controller);
                }
            }
        }
        Effect::MoveAnyCounters { from, to } => {
            let Some(dest) = object_ids(s, ctx, to).first().copied() else {
                return Progress::Continue;
            };
            move_any_counters(s, ctx, from, dest);
        }
        Effect::MoveCounterOfEachNewKind { from, to } => {
            if let (Some(id), Some(dest)) = (
                object_ids(s, ctx, from).first().copied(),
                object_ids(s, ctx, to).first().copied(),
            ) && id != dest
            {
                let has = |id| s.object(id).map(|o| o.counters.clone()).unwrap_or_default();
                let there = has(dest);
                let kinds: Vec<CounterKind> = has(id)
                    .into_iter()
                    .filter(|(k, n)| *n > 0 && there.get(k).is_none_or(|n| *n == 0))
                    .map(|(k, _)| k)
                    .collect();
                for kind in kinds {
                    // Rule 122.5: not onto one that can't have them.
                    if !s.cant_have_counters(dest, &kind) {
                        move_counters(s, id, dest, &kind, 1, ctx.controller);
                    }
                }
            }
        }
        Effect::MoveChosenCounters { from, to } => {
            ctx.last_count = Some(0);
            let (Some(id), Some(dest)) = (
                object_ids(s, ctx, from).first().copied(),
                object_ids(s, ctx, to).first().copied(),
            ) else {
                return Progress::Continue;
            };
            if id == dest {
                return Progress::Continue;
            }
            let kinds: Vec<(CounterKind, u32)> = s
                .removable_counters(id)
                .into_iter()
                .filter(|(k, _)| !s.cant_have_counters(dest, k))
                .collect();
            let mut options = counter_removals(&kinds, u32::MAX);
            options.retain(|o| o.iter().any(|(_, n)| *n > 0));
            match options.as_slice() {
                [] => {}
                [only] => {
                    let moved = move_chosen_counters(s, id, dest, only, ctx.controller);
                    ctx.last_count = Some(moved as i32);
                }
                _ => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::RemoveCounters {
                            from: Target::Object(id),
                            options,
                            onto: Some(dest),
                        },
                    };
                }
            }
        }
        Effect::PutCountersOfThoseKinds { on } => {
            for id in object_ids(s, ctx, on) {
                for (kind, _) in ctx.event_counters.clone() {
                    put_counters(s, id, &kind, 1, ctx.controller);
                }
            }
        }
        Effect::RemoveCounters {
            from,
            counter,
            count,
        } => {
            // Rule 608.2h: determined once, before any is removed (per
            // listing of an object, `Amount::Listings`: "for each counter
            // you put on a creature this way, remove one from it").
            let each: Vec<(ObjectId, u32)> = objects(s, ctx, from)
                .into_iter()
                .map(|(id, listings)| {
                    ctx.listings = listings;
                    (id, amount(s, ctx, count).max(0) as u32)
                })
                .collect();
            ctx.listings = 1;
            let mut removed = 0;
            for (id, n) in each {
                removed += remove_counters(s, id, counter, n, Some(ctx.controller));
            }
            ctx.last_count = Some(removed as i32);
        }
        Effect::RemoveUpToCounters { from, max } => {
            ctx.last_count = Some(0);
            // Rule 107.3a: "up to X", X as announced.
            let max = amount(s, ctx, max).max(0) as u32;
            return remove_up_to_counters(s, ctx, from, max, false);
        }
        // Rules 122.1 / 608.2d: asked object by object and kind by kind, the
        // total removed in `LastCount`.
        Effect::RemoveCountersFromAmong {
            from,
            counter,
            count,
            max,
        } => {
            // Rule 608.2h: how many is determined once.
            let count = count.as_ref().map(|n| amount(s, ctx, n).max(0) as u32);
            queue.push_front(Effect::RemoveCountersFromAmongNext {
                remaining: object_ids(s, ctx, from),
                counter: counter.clone(),
                after: None,
                removed: 0,
                max: max.as_ref().map(|n| amount(s, ctx, n).max(0) as u32),
                asked: false,
                count,
            });
        }
        Effect::RemoveCountersFromAmongNext {
            remaining,
            counter,
            after,
            removed,
            max,
            asked,
            count,
        } => {
            let mut removed = removed
                + if *asked {
                    ctx.last_count.unwrap_or(0).max(0) as u32
                } else {
                    0
                };
            // What's still to ask about: the kinds on each object, those of
            // the first of them after the one last asked about.
            let mut there: Vec<(usize, CounterKind, u32)> = vec![];
            for (i, id) in remaining.iter().enumerate() {
                let after = after.as_ref().filter(|_| i == 0);
                there.extend(
                    s.removable_counters(*id)
                        .into_iter()
                        .filter(|(kind, _)| {
                            counter.as_ref().is_none_or(|c| c == kind)
                                && after.is_none_or(|a| kind > a)
                        })
                        .map(|(kind, have)| (i, kind, have)),
                );
            }
            for (at, (i, kind, have)) in there.iter().enumerate() {
                // With a number to remove in all, no more than are still to
                // remove, and no fewer than the others leave to this kind.
                let (least, most) = match count {
                    // Rule 608.2d: "up to N" in all.
                    None => {
                        let left = max.map_or(u32::MAX, |max| max.saturating_sub(removed));
                        (0, left.min(*have))
                    }
                    Some(count) => {
                        let left = count.saturating_sub(removed);
                        let others = there[at + 1..].iter().map(|(.., n)| n).sum();
                        (left.saturating_sub(others).min(*have), left.min(*have))
                    }
                };
                let id = remaining[*i];
                if least == most {
                    if most > 0 {
                        removed += remove_counters(s, id, kind, most, Some(ctx.controller));
                    }
                    continue;
                }
                queue.push_front(Effect::RemoveCountersFromAmongNext {
                    remaining: remaining[*i..].to_vec(),
                    counter: counter.clone(),
                    after: Some(kind.clone()),
                    removed,
                    max: *max,
                    asked: true,
                    count: *count,
                });
                let options = counter_removals(&[(kind.clone(), most)], most);
                return Progress::Pause {
                    player: ctx.chooser.unwrap_or(ctx.controller),
                    choice: EffectChoice::RemoveCounters {
                        from: Target::Object(id),
                        onto: None,
                        options: options.into_iter().skip(least as usize).collect(),
                    },
                };
            }
            ctx.last_count = Some(removed as i32);
        }
        Effect::RemoveCountersOfAnyKind { from, count } => {
            ctx.last_count = Some(0);
            let n = amount(s, ctx, count).max(0) as u32;
            return remove_up_to_counters(s, ctx, from, n, true);
        }
        // Rule 122.1: every counter of every kind.
        Effect::RemoveAllCounters(what) => {
            let mut removed = 0;
            for id in object_ids(s, ctx, what) {
                let kinds: Vec<(CounterKind, u32)> = s
                    .object(id)
                    .map(|o| o.counters.iter().map(|(k, n)| (k.clone(), *n)).collect())
                    .unwrap_or_default();
                for (kind, n) in kinds {
                    removed += remove_counters(s, id, &kind, n, Some(ctx.controller));
                }
            }
            ctx.last_count = Some(removed as i32);
        }
        Effect::DoubleCounters { on, counter } => {
            // Rule 701.10e: for each kind, add as many as are already there.
            for id in object_ids(s, ctx, on) {
                let existing: Vec<(CounterKind, u32)> = s
                    .object(id)
                    .map(|o| {
                        o.counters
                            .iter()
                            .filter(|(k, _)| counter.as_ref().is_none_or(|c| c == *k))
                            .map(|(k, n)| (k.clone(), *n))
                            .collect()
                    })
                    .unwrap_or_default();
                for (kind, n) in existing {
                    put_counters(s, id, &kind, n, ctx.controller);
                }
            }
        }
        // Rules 122.1 / 608.2h: the kinds among them as it begins, each
        // then put on one of those objects.
        Effect::CounterOfEachKindAmong { among, onto } => {
            let kinds = counter_kinds_among(s, ctx, among);
            let candidates = object_ids(s, ctx, onto);
            for counter in kinds.into_iter().rev() {
                queue.push_front(Effect::CounterOnOneOf {
                    counter,
                    candidates: candidates.clone(),
                });
            }
        }
        // Rules 122.1 / 608.2d: for each kind among them as it begins, one
        // of it or one of the other kind, or neither.
        Effect::MayCounterForEachKindAmong { among, onto, or } => {
            let put = |counter: &crate::object::CounterKind| Effect::PutCounters {
                on: onto.clone(),
                counter: counter.clone(),
                count: Amount::Fixed(1),
            };
            for kind in counter_kinds_among(s, ctx, among).into_iter().rev() {
                let one = if kind == *or {
                    put(or)
                } else {
                    Effect::ChoiceOf(vec![put(or), put(&kind)])
                };
                queue.push_front(Effect::Optional {
                    effect: Box::new(one),
                });
            }
        }
        // Rules 122.6 / 608.2d: the kind first, then one on each at once.
        Effect::CounterOfChosenKind {
            on,
            onto,
            only_if_lacking,
        } => {
            let Some(id) = object_ids(s, ctx, on).first().copied() else {
                return Progress::Continue;
            };
            let kinds: Vec<crate::object::CounterKind> =
                s.object(id).map(kinds_on).unwrap_or_default();
            let with = |counter: crate::object::CounterKind| {
                if *only_if_lacking {
                    Effect::CounterWhereLacking {
                        on: object_ids(s, ctx, onto),
                        counter,
                    }
                } else {
                    Effect::PutCounters {
                        on: onto.clone(),
                        counter,
                        count: Amount::Fixed(1),
                    }
                }
            };
            match kinds.as_slice() {
                [] => {}
                [kind] => queue.push_front(with(kind.clone())),
                _ => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::CounterKind {
                            object: id,
                            moving: Some(Box::new(with(kinds[0].clone()))),
                            options: kinds,
                            onto: None,
                            optional: false,
                        },
                    };
                }
            }
        }
        Effect::CounterWhereLacking { on, counter } => {
            let by = ctx.performer.unwrap_or(ctx.controller);
            for id in on {
                let lacks = s
                    .object(*id)
                    .is_some_and(|o| o.counters.get(counter).is_none_or(|n| *n == 0));
                if lacks {
                    put_counters(s, *id, counter, 1, by);
                }
            }
        }
        // Rules 122.6 / 608.2d: the controller chooses which one gets it.
        Effect::CounterOnOneOf {
            counter,
            candidates,
        } => {
            let alive: Vec<ObjectId> = candidates
                .iter()
                .copied()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
                .collect();
            match alive.as_slice() {
                [] => {}
                [only] => {
                    put_counters(s, *only, counter, 1, ctx.controller);
                }
                _ => {
                    queue.push_front(Effect::PutCounters {
                        on: Objects::LastChosen,
                        counter: counter.clone(),
                        count: Amount::Fixed(1),
                    });
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::ChooseObjects {
                            count: 1,
                            candidates: alive,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                            add_to_chosen: false,
                            counter: Some(counter.clone()),
                            counter_removed: false,
                            chosen_for: crate::state::ChosenFor::Nothing,
                            wanted: None,
                        },
                    };
                }
            }
        }
        // Rules 608.2d / 122.1.
        Effect::ChooseForCounter {
            filter,
            counter,
            remove,
        } => {
            let candidates = matching(s, ctx, filter);
            if candidates.is_empty() {
                ctx.last_chosen = vec![];
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.chooser.unwrap_or(ctx.controller),
                choice: EffectChoice::ChooseObjects {
                    count: candidates.len(),
                    candidates,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                    add_to_chosen: false,
                    counter: Some(counter.clone()),
                    counter_removed: *remove,
                    chosen_for: crate::state::ChosenFor::Nothing,
                    wanted: ctx.wanted_number(s, filter, ctx.controller, true),
                },
            };
        }
        Effect::Proliferate => {
            // Rule 614.1a: "if you would proliferate, proliferate twice
            // instead" (each such effect once, 614.5, in the order of 616.1).
            let p = ctx.controller;
            let mut count: u32 = 1;
            crate::engine::replacement::apply_all(
                s,
                &mut count,
                p,
                crate::target::Target::Player(p),
                |s, count| {
                    msg!(
                        "replacement-event-proliferate",
                        player = s.player_arg(p),
                        count = *count
                    )
                },
                |s, count| {
                    if *count == 0 {
                        return vec![];
                    }
                    count_modifying_effects(
                        s,
                        |event, src| matches!(event, ProposedEvent::Proliferate { who } if GameState::who_ok(*who, p, src.controller)),
                    )
                },
                |_, count, instead| *count = modified_counter_count(*count, &instead),
            );
            for _ in 0..count {
                queue.push_front(Effect::ProliferateOnce);
            }
        }
        Effect::ProliferateOnce => {
            // Rule 701.34a: the choice is among permanents and players that
            // have a counter.
            let objects: Vec<ObjectId> = s
                .permanents()
                .filter(|o| o.counters.values().any(|n| *n > 0))
                .map(|o| o.id)
                .collect();
            let players: Vec<PlayerId> = s
                .players_in_game()
                .filter(|p| s.player(*p).counters.values().any(|n| *n > 0))
                .collect();
            if objects.is_empty() && players.is_empty() {
                // Rule 701.34a: proliferating with nothing to choose is
                // still proliferating ("whenever you proliferate").
                triggers::fire(
                    s,
                    crate::event::GameEvent::Proliferated {
                        player: ctx.controller,
                    },
                );
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.controller,
                choice: EffectChoice::Proliferate { objects, players },
            };
        }
        // Rules 122.6 / 608.2d: one more of a kind already there, chosen
        // as it resolves.
        Effect::AnotherCounterOfChosenKind {
            on,
            or_remove,
            optional,
        } => {
            let id = match object_ids(s, ctx, on).as_slice() {
                [] => return Progress::Continue,
                [id] => *id,
                _ => {
                    queue.push_front(Effect::ForEachObject {
                        what: on.clone(),
                        effect: Box::new(Effect::AnotherCounterOfChosenKind {
                            on: Objects::Affected,
                            or_remove: *or_remove,
                            optional: *optional,
                        }),
                    });
                    return Progress::Continue;
                }
            };
            // Rule 608.2d: with `or_remove`, add or remove one of the kind
            // chosen, as the controller chooses next.
            let then = |kind: crate::object::CounterKind| {
                Effect::ChoiceOf(vec![
                    Effect::RemoveCounters {
                        from: on.clone(),
                        counter: kind.clone(),
                        count: Amount::Fixed(1),
                    },
                    Effect::PutCounters {
                        on: on.clone(),
                        counter: kind,
                        count: Amount::Fixed(1),
                    },
                ])
            };
            let kinds: Vec<crate::object::CounterKind> = s
                .object(id)
                .map(|o| {
                    o.counters
                        .iter()
                        .filter(|(_, n)| **n > 0)
                        .map(|(k, _)| k.clone())
                        .collect()
                })
                .unwrap_or_default();
            match kinds.as_slice() {
                [] => {}
                [kind] if *or_remove && !*optional => queue.push_front(then(kind.clone())),
                [kind] if !*optional => {
                    crate::engine::resolve::put_counters(s, id, kind, 1, ctx.controller);
                }
                _ => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::CounterKind {
                            object: id,
                            moving: or_remove.then(|| Box::new(then(kinds[0].clone()))),
                            options: kinds,
                            onto: None,
                            optional: *optional,
                        },
                    };
                }
            }
        }
        // Rule 122.6: one more of each kind already there.
        // Rules 122.6 / 608.2d: "put another counter of that kind on it or
        // remove one from it", chosen for each kind on it now.
        Effect::AnotherCounterOfEachKind {
            target,
            or_remove: true,
        } => {
            let kinds: Vec<crate::object::CounterKind> = ctx
                .object_target(*target)
                .and_then(|id| s.object(id))
                .filter(|o| o.is_on_battlefield())
                .map(|o| {
                    o.counters
                        .iter()
                        .filter(|(_, n)| **n > 0)
                        .map(|(k, _)| k.clone())
                        .collect()
                })
                .unwrap_or_default();
            let on = Objects::Target(*target);
            for kind in kinds.into_iter().rev() {
                queue.push_front(Effect::ChoiceOf(vec![
                    Effect::PutCounters {
                        on: on.clone(),
                        counter: kind.clone(),
                        count: Amount::Fixed(1),
                    },
                    Effect::RemoveCounters {
                        from: on.clone(),
                        counter: kind,
                        count: Amount::Fixed(1),
                    },
                ]));
            }
        }
        Effect::AnotherCounterOfEachKind { target, .. } => {
            if let Some(t) = ctx.target(*target) {
                super::super::choices::another_counter_of_each_kind(s, t, ctx.controller);
            }
        }
        // Rules 122.1 / 122.6: counters put on players (poison, 122.1f;
        // energy, 107.14).
        Effect::PlayerCounters {
            player,
            counter,
            count,
        } => {
            for p in players(s, ctx, *player) {
                // Rule 608.2h: the number as it resolves, for each player
                // ("that player" bound to them).
                let mut bound = ctx.clone();
                bound.that_player = Some(p);
                let count = amount(s, &bound, count).max(0) as u32;
                // Rule 122.6: the player performing the instruction puts them:
                // the effect's controller, or who pays a cost of getting them.
                let by = ctx.performer.unwrap_or(ctx.controller);
                s.give_player_counters(p, counter, count, by);
            }
        }
        // Rules 122.1 / 107.14: counters removed from players (paying
        // energy); a player can't lose more than they have.
        Effect::RemovePlayerCounters {
            player,
            counter,
            count,
        } => {
            let mut removed = 0;
            for p in players(s, ctx, *player) {
                let mut bound = ctx.clone();
                bound.that_player = Some(p);
                let count = amount(s, &bound, count).max(0) as u32;
                removed += remove_counters_from(
                    s,
                    Target::Player(p),
                    counter,
                    count,
                    Some(ctx.controller),
                );
            }
            ctx.last_count = Some(removed as i32);
        }
        // Rule 701.10e: for each kind, the player gets as many as they have.
        Effect::DoublePlayerCounters { player, counter } => {
            for p in players(s, ctx, *player) {
                let existing = s.player(p).counters.clone();
                for (kind, n) in existing {
                    if counter.as_ref().is_none_or(|c| *c == kind) {
                        s.give_player_counters(p, &kind, n, ctx.controller);
                    }
                }
            }
        }
        // Rule 122.1: a player's counters, of every kind, are removed.
        Effect::LoseAllCounters(player) => {
            let mut removed = 0;
            for p in players(s, ctx, *player) {
                for (kind, n) in s.player(p).counters.clone() {
                    removed +=
                        remove_counters_from(s, Target::Player(p), &kind, n, Some(ctx.controller));
                }
            }
            ctx.last_count = Some(removed as i32);
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// The kinds of counter on `o` (rule 122.1).
fn kinds_on(o: &crate::object::GameObject) -> Vec<crate::object::CounterKind> {
    o.counters
        .iter()
        .filter(|(_, n)| **n > 0)
        .map(|(kind, _)| kind.clone())
        .collect()
}

/// Rule 122.1: the kinds of counter on the permanents matching `among`, each
/// once.
fn counter_kinds_among(
    s: &GameState,
    ctx: &ResolutionContext,
    among: &ObjectFilter,
) -> Vec<crate::object::CounterKind> {
    let mut kinds = vec![];
    for id in &s.battlefield {
        if !targets::object_matches(s, among, *id, Asker::of(ctx)) {
            continue;
        }
        for kind in s.object(*id).map(kinds_on).unwrap_or_default() {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
    }
    kinds
}

/// Every way to remove at most `max` counters from an object with these
/// counters: how many of each kind, removing none first.
fn counter_removals(kinds: &[(CounterKind, u32)], max: u32) -> Vec<Vec<(CounterKind, u32)>> {
    let Some(((kind, have), rest)) = kinds.split_first() else {
        return vec![vec![]];
    };
    let mut out = vec![];
    for n in 0..=(*have).min(max) {
        for mut tail in counter_removals(rest, max - n) {
            if n > 0 {
                tail.insert(0, (kind.clone(), n));
            }
            out.push(tail);
        }
    }
    out.sort_by_key(|o| o.iter().map(|(_, n)| *n).sum::<u32>());
    out
}

/// Rules 122.5 / 608.2d: the controller chooses how many counters of each
/// kind move from each of `from` onto `dest`; then they all do.
fn move_any_counters(s: &mut GameState, ctx: &ResolutionContext, from: &Objects, dest: ObjectId) {
    let mut moves: Vec<(ObjectId, CounterKind, u32)> = vec![];
    for id in object_ids(s, ctx, from) {
        // Not onto the object it's on, or one that can't have it.
        if id == dest {
            continue;
        }
        for (kind, has) in s.removable_counters(id) {
            if s.cant_have_counters(dest, &kind) {
                continue;
            }
            let numbers: Vec<u32> = (0..=has).collect();
            let question = Decision::EffectChoice {
                player: ctx.controller,
                choice: EffectChoice::RemoveCounters {
                    from: Target::Object(id),
                    options: counter_removals(&[(kind.clone(), has)], has),
                    onto: Some(dest),
                },
            };
            match ask(s, question, Shown::Now, |_, answer| {
                option_of(&numbers, answer)
            }) {
                Some(0) => {}
                Some(n) => moves.push((id, kind, n)),
                None => return,
            }
        }
    }
    let mut onto: Vec<(CounterKind, u32)> = vec![];
    for (id, kind, n) in moves {
        let n = remove_counters(s, id, &kind, n, Some(ctx.controller));
        match onto.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, total)) => *total += n,
            None => onto.push((kind, n)),
        }
    }
    for (kind, n) in onto.into_iter().filter(|(_, n)| *n > 0) {
        put_counters(s, dest, &kind, n, ctx.controller);
    }
}

fn remove_up_to_counters(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    from: &Objects,
    max: u32,
    exactly: bool,
) -> Progress {
    if let Some((holder, kinds)) = counters_held(s, ctx, from) {
        let mut options = counter_removals(&kinds, max);
        if exactly {
            let total: u32 = kinds.iter().map(|(_, n)| *n).sum();
            let n = total.min(max);
            options.retain(|o| o.iter().map(|(_, k)| *k).sum::<u32>() == n);
            if options.len() == 1 {
                let mut removed = 0;
                for (kind, k) in &options[0] {
                    removed += remove_counters_from(s, holder, kind, *k, Some(ctx.controller));
                }
                ctx.last_count = Some(removed as i32);
                return Progress::Continue;
            }
        }
        if options.len() > 1 {
            return Progress::Pause {
                player: ctx.controller,
                choice: EffectChoice::RemoveCounters {
                    from: holder,
                    options,
                    onto: None,
                },
            };
        }
    }
    Progress::Continue
}
