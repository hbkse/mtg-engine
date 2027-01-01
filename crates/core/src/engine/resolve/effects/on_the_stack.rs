//! Spells and abilities on the stack: countered, copied, and given other targets.

use super::super::context::{amount, first_object, moved, object_ids, players};
use super::super::{Progress, leave_stack};
use super::{
    add_continuous_with, cant_be_countered, change_x, chose_at_random, count_modifying_effects,
    modified_counter_count,
};
use crate::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use crate::effect::{
    Amount, CopyStage, CopyTargets, CounteredDestination, Effect, Objects, PlayerRef,
};
use crate::engine::asker::Asker;
use crate::engine::{targets, triggers, zones};
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::stack::{StackEntry, StackSource};
use crate::state::{ContinuousEffectKind, Duration, EffectChoice, GameState, ResolutionContext};
use crate::target::{ObjectFilter, Target};
use crate::zone::Zone;
use std::collections::VecDeque;

/// Follows one of the instructions `super::step` sends here.
pub(super) fn follow(
    s: &mut GameState,
    effect: &Effect,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    match effect {
        Effect::Counter {
            target,
            exile_instead,
        } => {
            if let Some(id) = first_object(ctx, target) {
                counter_on_stack(
                    s,
                    ctx,
                    queue,
                    id,
                    exile_instead
                        .as_ref()
                        .map(|f| (f, CounteredDestination::Exile)),
                );
            }
        }
        Effect::CounterInstead { target, spells, to } => {
            if let Some(id) = ctx.object_target(*target) {
                counter_on_stack(s, ctx, queue, id, Some((spells, *to)));
            }
        }
        Effect::ChangeATargetTo { target, to } => {
            // Rule 115.7b: one target of that spell or ability becomes the
            // object, if that's a legal target for it (115.7a).
            let Some(id) = first_object(ctx, target) else {
                return Progress::Continue;
            };
            let Some(new) = object_ids(s, ctx, to).first().copied() else {
                return Progress::Continue;
            };
            change_a_target_to(s, queue, id, new);
        }
        // Rule 115.7: the new target is picked at random among all the legal
        // ones, the one it has included (ruling); with no legal one, it
        // keeps the target it has.
        Effect::ReselectTargetAtRandom {
            target,
            every,
            not_objects,
            not_players,
        } => {
            let Some(id) = first_object(ctx, target) else {
                return Progress::Continue;
            };
            let Some(entry) = targets::stack_entry(s, id).cloned() else {
                return Progress::Continue;
            };
            let places = targets::chosen_places(&entry.target_specs, &entry.targets);
            if places.len() != 1 && !every {
                return Progress::Continue;
            }
            // Rule 115.7: each instance of the word "target" on its own.
            let mut chose = false;
            for place in places {
                chose |= reselect_at_random(s, ctx, id, &place, not_objects.as_ref(), *not_players);
            }
            if chose {
                chose_at_random(s, ctx.controller, crate::event::RandomChoice::Targets);
            }
        }
        Effect::SetTargetOf { entry, index, to } => {
            if let Some(e) = s.stack.iter_mut().find(|e| {
                matches!(e.source, StackSource::Spell(x) if x == *entry)
                    || e.ability_id == Some(*entry)
            }) && let Some(place) = targets::chosen_places(&e.target_specs, &e.targets)
                .into_iter()
                .find(|place| place.contains(index))
            {
                for i in place {
                    e.targets[i] = Target::Object(*to);
                }
                let what = e.clone();
                s.log(msg!(
                    "log-target-becomes",
                    card = s.entry_name(&what),
                    index = *index,
                    to = s.name_arg(*to)
                ));
                // Rule 115.1: it becomes the target.
                triggers::fire_became_targets(
                    s,
                    &[Target::Object(*to)],
                    *entry,
                    what.controller,
                    !what.is_spell(),
                    &[],
                );
            }
        }
        Effect::CounterAll {
            spells,
            abilities,
            unless_pays,
        } => {
            // Rule 701.6a: every matching spell and ability on the stack,
            // judged as this instruction begins.
            let mut chosen: Vec<ObjectId> = vec![];
            let mut controllers: Vec<PlayerId> = vec![];
            for e in &s.stack {
                match &e.source {
                    StackSource::Spell(id) => {
                        if spells
                            .as_ref()
                            .is_some_and(|f| targets::object_matches(s, f, *id, Asker::of(ctx)))
                        {
                            chosen.push(*id);
                            controllers.push(e.controller);
                        }
                    }
                    StackSource::Ability { .. } => {
                        if let Some(id) = e.ability_id
                            && abilities.is_some_and(|who| {
                                GameState::who_ok(who, e.controller, ctx.controller)
                            })
                        {
                            chosen.push(id);
                            controllers.push(e.controller);
                        }
                    }
                }
            }
            // Rules 118.12 / 101.4: "unless its controller pays": each
            // controller in APNAP order decides for each of theirs (the
            // topmost first), then those not paid for are countered at the
            // same time.
            if let Some(cost) = unless_pays {
                let order = s.apnap_order();
                let mut items: Vec<(ObjectId, PlayerId)> =
                    chosen.into_iter().zip(controllers).rev().collect();
                items.sort_by_key(|(_, p)| order.iter().position(|q| q == p));
                ctx.last_chosen = vec![];
                queue.push_front(Effect::CounterUnpaid);
                for (id, p) in items.into_iter().rev() {
                    queue.push_front(Effect::PayOrElse {
                        payer: PlayerRef::Specific(p),
                        cost: cost.clone(),
                        then: None,
                        otherwise: Some(Box::new(Effect::MarkUnpaid(id))),
                    });
                }
                return Progress::Continue;
            }
            let mut countered = 0;
            let mut cards = vec![];
            for id in chosen {
                if counter_on_stack(s, ctx, queue, id, None) {
                    countered += 1;
                    cards.extend(ctx.last_moved.iter().copied());
                }
            }
            moved(s, ctx, cards);
            ctx.last_count = Some(countered);
        }
        Effect::MarkUnpaid(id) => ctx.last_chosen.push(*id),
        Effect::CounterUnpaid => {
            let mut countered = 0;
            let mut cards = vec![];
            for id in std::mem::take(&mut ctx.last_chosen) {
                if counter_on_stack(s, ctx, queue, id, None) {
                    countered += 1;
                    cards.extend(ctx.last_moved.iter().copied());
                }
            }
            moved(s, ctx, cards);
            ctx.last_count = Some(countered);
        }
        Effect::ExileAsItResolves {
            spells,
            counters,
            plotted,
            if_you_do,
            optional,
        } => {
            // Rule 614.1a: the replacement exists from now on; it applies
            // to the spell only while it's that object on the stack (400.7).
            let affected: Vec<ObjectId> = object_ids(s, ctx, spells)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Stack))
                .collect();
            if !affected.is_empty() {
                add_continuous_with(
                    s,
                    ContinuousEffectKind::ExileAsItResolves {
                        counters: counters.clone(),
                        plotted: *plotted,
                        if_you_do: if_you_do.clone().map(|e| (ctx.controller, e)),
                        may: optional.then_some(ctx.controller),
                    },
                    affected,
                    Duration::Permanent,
                );
            }
        }
        Effect::NextSpellThisTurn { spells, ability } => {
            // Rules 608.2h / 611.2f: a cost change's amount ("costs {X}
            // less, where X is this creature's power as this ability
            // resolves") is fixed now, for this ability's controller and
            // source, not judged for the spell it later applies to.
            let fixed = |a: &Amount| Amount::Fixed(amount(s, ctx, a));
            let ability = match &**ability {
                Ability::CostsLessBy(a) => Ability::CostsLessBy(fixed(a)),
                Ability::CostsMoreBy(a) => Ability::CostsMoreBy(fixed(a)),
                // "Of the chosen type" is what was chosen by now (607.2d).
                other => ctx.capture_live(s, other),
            };
            let spells = ctx.capture(s, spells);
            s.next_spell_effects.push((ctx.controller, spells, ability));
        }
        Effect::CopyAbility { target } => {
            let Some(entry) = first_object(ctx, target)
                .and_then(|id| entry_to_copy(s, ctx, id))
                .filter(|e| !e.is_spell())
            else {
                return Progress::Continue;
            };
            if copy_ability(s, &entry, ctx.controller, None).is_none() {
                return Progress::Continue;
            }
            // Rule 707.10c: new targets may be chosen.
            if let Some(choice) = new_targets_of_copy(s) {
                return Progress::Pause {
                    player: ctx.controller,
                    choice,
                };
            }
        }
        Effect::DoubleX(what) => {
            for id in object_ids(s, ctx, what) {
                change_x(s, id, |x| x.saturating_mul(2));
            }
        }
        Effect::CopySpellForEachOtherTarget {
            target,
            among,
            copier,
            stage,
        } => {
            // Rule 707.10c: the player who copies it controls the copies.
            let Some(copier) = players(s, ctx, *copier).first().copied() else {
                return Progress::Continue;
            };
            let Some(id) = first_object(ctx, target) else {
                return Progress::Continue;
            };
            let Some(entry) = entry_to_copy(s, ctx, id) else {
                return Progress::Continue;
            };
            // Rule 707.10d: one copy per other permanent or player it could
            // target (for its own controller), each of the copy's targets
            // being that one.
            let others: Vec<Vec<Target>> = {
                let s: &GameState = s;
                let _layers = s.layer_session();
                let players = s.players.iter().map(|p| Target::Player(p.id));
                let permanents = s
                    .objects
                    .iter()
                    .filter(|(_, o)| o.is_on_battlefield())
                    .map(|(id, _)| Target::Object(*id));
                players
                    .chain(permanents)
                    .filter(|t| {
                        !entry
                            .targets
                            .iter()
                            .all(|x| x == t || *x == Target::Unchosen)
                    })
                    .filter(|t| match (t, among) {
                        (_, None) => true,
                        (Target::Object(o), Some(f)) => {
                            targets::object_matches(s, f, *o, Asker::of(ctx))
                        }
                        (_, Some(_)) => false,
                    })
                    .filter_map(|t| targeting_only(s, &entry, entry.controller, t))
                    .collect()
            };
            if entry.is_spell() && *stage == CopyStage::Begins {
                moved(s, ctx, vec![]);
                // Rule 614.1a: additional copies, with the original's targets
                // until new ones are chosen.
                let more = additional_copies(s, copier, id, others.len() as u32);
                if more > 0 {
                    queue.push_front(Effect::CopySpellForEachOtherTarget {
                        target: target.clone(),
                        among: among.clone(),
                        copier: PlayerRef::Specific(copier),
                        stage: CopyStage::GoesOn,
                    });
                    queue.push_front(Effect::CopySpell {
                        spells: target.clone(),
                        count: Amount::Fixed(more as i32),
                        except: Default::default(),
                        copy_targets: CopyTargets::MayChooseNew,
                        copier: PlayerRef::Specific(copier),
                        stage: CopyStage::Additional,
                    });
                    return Progress::Continue;
                }
            }
            // Their order is the controller's choice (707.10d): a default
            // order, tagged as one reorderable batch like simultaneous
            // triggers (`StackEntry::trigger_batch`).
            let batch =
                (others.len() > 1 && !entry.is_spell()).then(|| triggers::next_batch_number(s));
            for targets in others {
                let copy = if entry.is_spell() {
                    let except = crate::ability::CopyExceptions::default();
                    copy_spell(s, ctx, id, copier, &except, Some(targets.clone()))
                } else {
                    copy_ability(s, &entry, copier, Some(targets.clone()))
                };
                // Rule 113.6g: it can't be copied.
                let Some(copy) = copy else {
                    return Progress::Continue;
                };
                if let Some(e) = s.stack.last_mut() {
                    e.trigger_batch = batch;
                }
                // Rules 707.10c / 115.1: the copy is put onto the stack
                // targeting it.
                triggers::fire_became_targets(s, &targets, copy, copier, !entry.is_spell(), &[]);
            }
            // The additional copies are ordered with them.
            if entry.is_spell() {
                tag_copies(s, &ctx.last_moved);
            }
        }
        Effect::CopySpell {
            spells,
            count,
            except,
            copy_targets,
            copier,
            stage,
        } => {
            let n = amount(s, ctx, count).max(0);
            if n == 0 {
                return Progress::Continue;
            }
            let except = &except.computed(|a| amount(s, ctx, a));
            let ids = object_ids(s, ctx, spells);
            // Rule 707.10: "copy each of those spells": one spell at a time,
            // each copied `count` times before the next.
            if ids.len() > 1 {
                for id in ids.into_iter().rev() {
                    queue.push_front(Effect::CopySpell {
                        spells: Objects::Matching(
                            ObjectFilter::in_zone(crate::target::FilterZone::Stack)
                                .with(crate::target::Predicate::ObjectIn(vec![id])),
                        ),
                        count: Amount::Fixed(n),
                        except: except.clone(),
                        copy_targets: copy_targets.clone(),
                        copier: *copier,
                        stage: CopyStage::Begins,
                    });
                }
                return Progress::Continue;
            }
            let Some(id) = ids.first().copied() else {
                return Progress::Continue;
            };
            // Rule 707.10c: the player who copies it controls the copies.
            let who = *copier;
            let Some(copier) = players(s, ctx, who).first().copied() else {
                return Progress::Continue;
            };
            // Rule 707.10e: "the copy targets [object]": every target of the
            // copy is that object; if it isn't a legal target for each of
            // them, the copy isn't created.
            let named = match copy_targets {
                CopyTargets::Become(to) => {
                    let new = object_ids(s, ctx, to).first().copied();
                    let only = new.zip(entry_to_copy(s, ctx, id)).and_then(|(new, entry)| {
                        targeting_only(s, &entry, copier, Target::Object(new))
                    });
                    match only {
                        Some(targets) => Some(targets),
                        None => {
                            s.log(msg!("log-not-copied", card = s.name_arg(id)));
                            return Progress::Continue;
                        }
                    }
                }
                _ => None,
            };
            let left = |count: i32, stage: CopyStage| Effect::CopySpell {
                spells: spells.clone(),
                count: Amount::Fixed(count),
                except: except.clone(),
                copy_targets: copy_targets.clone(),
                copier: who,
                stage,
            };
            if *stage == CopyStage::Begins {
                moved(s, ctx, vec![]);
                // Rule 614.1a: "copy it that many times plus an additional
                // time" replaces the whole instruction.
                let more = additional_copies(s, copier, id, n as u32) as i32;
                if more > 0 {
                    queue.push_front(left(n, CopyStage::GoesOn));
                    queue.push_front(left(more, CopyStage::Additional));
                    return Progress::Continue;
                }
            }
            let stage = match stage {
                CopyStage::Begins => CopyStage::GoesOn,
                begun => *begun,
            };
            if n > 1 {
                queue.push_front(left(n - 1, stage));
            }
            if copy_spell(s, ctx, id, copier, except, named).is_none() {
                return Progress::Continue;
            }
            if *copy_targets != CopyTargets::MayChooseNew && stage != CopyStage::Additional {
                // Rule 707.10: the copy keeps the original's targets (or,
                // 707.10e, has the named one); nothing is chosen anew.
                let Some(entry) = s.stack.last() else {
                    return Progress::Continue;
                };
                let (fresh, copy) = (entry.targets.clone(), entry.source_object());
                // Rule 115.1: put onto the stack, it targets them.
                triggers::fire_became_targets(s, &fresh, copy, copier, false, &[]);
                if n == 1 {
                    tag_copies(s, &ctx.last_moved);
                }
                return Progress::Continue;
            }
            if let Some(choice) = new_targets_of_copy(s) {
                return Progress::Pause {
                    player: copier,
                    choice,
                };
            }
        }
        Effect::CopySpellBy { spell, copier } => {
            // Rules 707.10 / 707.10c: each of those players creates and
            // controls a copy and may choose new targets for it, in turn.
            let Some(id) = object_ids(s, ctx, spell).first().copied() else {
                return Progress::Continue;
            };
            moved(s, ctx, vec![]);
            let mut each = vec![];
            for p in players(s, ctx, *copier) {
                each.push(Effect::CopySpell {
                    spells: spell.clone(),
                    // Rule 614.1a: and the additional copies.
                    count: Amount::Fixed(1 + additional_copies(s, p, id, 1) as i32),
                    except: Default::default(),
                    copy_targets: CopyTargets::MayChooseNew,
                    copier: PlayerRef::Specific(p),
                    stage: CopyStage::GoesOn,
                });
            }
            for one in each.into_iter().rev() {
                queue.push_front(one);
            }
        }
        // Rule 115.7a: all of its targets change, each to another legal one,
        // or none does (a target that can't change stays, and then none
        // changes). 115.7e: only the final set is checked for legality.
        Effect::ChangeTheTargetsOfTarget { target }
        | Effect::ChangeTargetOfTarget { target, .. } => {
            if let Some(id) = ctx.object_target(*target)
                && let Some(pos) = s.stack.iter().position(|e| {
                    matches!(e.source, StackSource::Spell(x) if x == id) || e.ability_id == Some(id)
                })
                && s.stack[pos].targets.iter().any(|t| *t != Target::Unchosen)
            {
                let mut entry = s.stack[pos].clone();
                // "The new target must be [something]": besides being one
                // the spell or ability can have.
                if let Effect::ChangeTargetOfTarget {
                    new_target: Some(new),
                    ..
                } = effect
                {
                    let new = match &**new {
                        crate::target::TargetFilter::Object(f) => {
                            crate::target::TargetFilter::Object(ctx.capture(s, f))
                        }
                        other => other.clone(),
                    };
                    for spec in &mut entry.target_specs {
                        spec.filter = crate::target::TargetFilter::AllOf(vec![
                            spec.filter.clone(),
                            new.clone(),
                        ]);
                    }
                }
                if !targets::every_target_can_change(s, &entry) {
                    s.log(msg!("log-target-cant-change", card = s.entry_name(&entry)));
                    return Progress::Continue;
                }
                let specs = targets::settled_specs(&entry);
                if let Some(choice) = targets::new_targets(s, pos, specs, true, false) {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice,
                    };
                }
            }
        }
        Effect::ChangeAnyTargetsOfTarget { target } => {
            // Rules 115.7c / 115.8: its targets, for the mode it has; the
            // mode doesn't change.
            if let Some(id) = first_object(ctx, target)
                && let Some(pos) = s.stack.iter().position(|e| {
                    matches!(e.source, StackSource::Spell(x) if x == id) || e.ability_id == Some(id)
                })
                && let specs = targets::settled_specs(&s.stack[pos])
                && let Some(choice) = targets::new_targets(s, pos, specs, false, false)
            {
                return Progress::Pause {
                    // Rule 608.2d: the controller chooses, or the player the
                    // effect names (`ChosenBy`).
                    player: ctx.chooser.unwrap_or(ctx.controller),
                    choice,
                };
            }
        }
        // Rule 707.10.
        Effect::PutOnStackAsRememberedSpell { card, player } => {
            if let Some(p) = players(s, ctx, *player).first().copied() {
                let spells = object_ids(s, ctx, card)
                    .into_iter()
                    .filter_map(|id| crate::mechanics::remembered_spell::put_on_stack(s, p, id))
                    .collect();
                moved(s, ctx, spells);
            }
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rule 113.6g: the spell has "this spell can't be copied".
fn cant_be_copied(s: &GameState, spell: ObjectId) -> bool {
    s.ability_list(spell).iter().any(|a| {
        matches!(
            a,
            crate::ability::Ability::Static(crate::ability::StaticAbility::CantBeCopied)
        )
    })
}

/// Rule 115.7b: one target of the spell or ability `id` (its object id or
/// `ability_id`) becomes `new`, if that's a legal target for it (115.7a);
/// with several targets it could replace, its controller chooses which.
fn change_a_target_to(
    s: &mut GameState,
    queue: &mut VecDeque<Effect>,
    id: ObjectId,
    new: ObjectId,
) {
    let Some(entry) = s
        .stack
        .iter()
        .find(|e| matches!(e.source, StackSource::Spell(x) if x == id) || e.ability_id == Some(id))
    else {
        return;
    };
    let mut target_ctx = ResolutionContext::new(entry.controller, entry.source_object());
    target_ctx.x = entry.x;
    target_ctx.event_amount = entry.event_amount;
    let specs = &targets::settled_specs(entry);
    // Rule 115.7f: a target of a divided effect changes with all its units.
    let slots: Vec<usize> = targets::chosen_places(specs, &entry.targets)
        .into_iter()
        .filter(|place| {
            let mut targets = entry.targets.clone();
            for &i in place {
                targets[i] = Target::Object(new);
            }
            targets != entry.targets
                && targets::validate_new_targets(
                    s,
                    specs,
                    &targets,
                    &entry.targets,
                    entry.controller,
                    Some(entry.source_object()),
                    entry.targeted_by(),
                )
                .is_ok()
                && targets::division_kept(specs, &entry.targets, &targets)
                && targets::check_target_set(s, specs, &targets, &target_ctx).is_ok()
        })
        .map(|place| place[0])
        .collect();
    let set = |index: usize| Effect::SetTargetOf {
        entry: id,
        index,
        to: new,
    };
    match slots.as_slice() {
        [] => s.log(msg!("log-targets-cant-change", card = s.entry_name(entry))),
        [one] => queue.push_front(set(*one)),
        // The controller chooses which target changes.
        several => queue.push_front(Effect::ChoiceOf(several.iter().map(|i| set(*i)).collect())),
    }
}

/// "If you would copy a spell one or more times, instead copy it that many
/// times plus an additional time" (rules 614.1a, 614.5): how many
/// additional copies `p` makes of `spell`, which they're to copy `copies`
/// times.
fn additional_copies(s: &mut GameState, p: PlayerId, spell: ObjectId, copies: u32) -> u32 {
    if copies == 0 || cant_be_copied(s, spell) {
        return 0;
    }
    let mut count = copies;
    crate::engine::replacement::apply_all(
        s,
        &mut count,
        p,
        crate::target::Target::Player(p),
        |s, count| {
            msg!(
                "replacement-event-copy-spell",
                player = s.player_arg(p),
                card = s.name_arg(spell),
                count = *count
            )
        },
        |s, _| {
            count_modifying_effects(
                s,
                |event, src| matches!(event, ProposedEvent::SpellCopied { by } if GameState::who_ok(*by, p, src.controller)),
            )
        },
        |_, count, instead| *count = modified_counter_count(*count, &instead),
    );
    count.saturating_sub(copies)
}

/// Rule 707.10d: copies of one spell put onto the stack together, with
/// different targets, are in the order of their controller's choice: a
/// default order, tagged as one reorderable batch like simultaneous
/// triggers (`StackEntry::trigger_batch`).
fn tag_copies(s: &mut GameState, copies: &[ObjectId]) {
    let is_one = |e: &StackEntry| matches!(e.source, StackSource::Spell(x) if copies.contains(&x));
    let mut targets = s.stack.iter().filter(|e| is_one(e)).map(|e| &e.targets);
    let first = targets.next();
    if targets.all(|t| Some(t) == first) {
        return;
    }
    let batch = triggers::next_batch_number(s);
    for e in s.stack.iter_mut().filter(|e| is_one(e)) {
        e.trigger_batch = Some(batch);
    }
}

/// The copies an instruction has made so far, `copy` among them: "the
/// copies" for what follows.
fn copied_too(s: &GameState, ctx: &mut ResolutionContext, copy: ObjectId) {
    let mut copies = std::mem::take(&mut ctx.last_moved);
    copies.push(copy);
    moved(s, ctx, copies);
}

/// The spell or ability on the stack that `id` (a spell's object id or an
/// ability's `ability_id`) is; rule 608.2h: or was as it last existed there,
/// if this spell or ability countered it or it has left the stack since
/// (Repeated Reverberation's ruling: the copies are still created).
fn entry_to_copy(s: &GameState, ctx: &ResolutionContext, id: ObjectId) -> Option<StackEntry> {
    let is_it = |e: &&StackEntry| match e.source {
        StackSource::Spell(x) => x == id,
        _ => e.ability_id == Some(id),
    };
    s.stack
        .iter()
        .find(is_it)
        .or_else(|| ctx.countered.iter().find(is_it))
        .or_else(|| s.left_stack.iter().rev().find(is_it))
        .cloned()
}

/// Rules 707.10 / 707.10b: puts a copy of the ability `entry` on the stack,
/// with the same source and the same choices, controlled by `copier`, and
/// `targets` instead of its own if they're given; it wasn't activated or
/// triggered, so nothing triggers on it. Returns the copy's `ability_id`,
/// or `None` for an ability that can't be copied (113.6g).
fn copy_ability(
    s: &mut GameState,
    entry: &StackEntry,
    copier: PlayerId,
    targets: Option<Vec<Target>>,
) -> Option<ObjectId> {
    if entry.cant_be_copied {
        return None;
    }
    let ability_id = s.new_stack_ability_id();
    s.log(msg!(
        "log-copies",
        player = s.player_arg(copier),
        card = s.entry_name(entry)
    ));
    s.stack.push(StackEntry {
        controller: copier,
        ability_id: Some(ability_id),
        targets: targets.unwrap_or_else(|| entry.targets.clone()),
        trigger_batch: None,
        // Rule 707.10: the copy wasn't activated; no mana was spent on it
        // (the choices made for it are copied, not that).
        mana_spent: vec![],
        mana_spent_snow: vec![],
        mana_spent_sources: vec![],
        ..entry.clone()
    });
    triggers::fire_put_on_stack(s, ability_id);
    Some(ability_id)
}

/// Rule 115.7: the target at `place` of the spell or ability `id` becomes one
/// picked at random among its legal targets, the one it has included, that
/// are neither `not_objects` nor `not_players`; it's unchanged if there are
/// none.
fn reselect_at_random(
    s: &mut GameState,
    ctx: &ResolutionContext,
    id: ObjectId,
    place: &[usize],
    not_objects: Option<&ObjectFilter>,
    not_players: Option<crate::target::ControllerFilter>,
) -> bool {
    let Some(entry) = targets::stack_entry(s, id).cloned() else {
        return false;
    };
    let mut legal = targets::target_options(s, &entry, place);
    let by = Asker::of(ctx);
    legal.retain(|t| match t {
        Target::Object(o) => !not_objects.is_some_and(|f| targets::object_matches(s, f, *o, by)),
        Target::Player(p) => !not_players.is_some_and(|f| targets::player_matches(s, f, *p, by)),
        Target::Unchosen => false,
    });
    if legal.is_empty() {
        return false;
    }
    let new = legal[s.rng.below(legal.len() as u64) as usize];
    let changed = entry.targets[place[0]] != new;
    if let Some(e) = s
        .stack
        .iter_mut()
        .find(|e| e.ability_id == Some(id) || (e.is_spell() && e.source_object() == id))
    {
        for &i in place {
            e.targets[i] = new;
        }
    }
    let to: Arg = match new {
        Target::Object(o) => s.name_arg(o),
        Target::Player(p) => s.player_arg(p),
        Target::Unchosen => return false,
    };
    s.log(msg!(
        "log-target-becomes",
        card = s.entry_name(&entry),
        index = place[0],
        to = to
    ));
    // Rule 115.1: it becomes the target, if it wasn't.
    if changed {
        triggers::fire_became_targets(s, &[new], id, entry.controller, !entry.is_spell(), &[]);
    }
    true
}

/// Rules 707.10 / 112.1a: puts a copy of the spell `id` on the stack (a
/// spell too), with the same choices (mode, targets, X, kicks; 700.2g: the
/// copy's controller can't choose a different mode), created and
/// controlled by `copier`, with the effect's exceptions (707.9b). The
/// spell is the one on the stack, or one this spell or ability countered,
/// as it last existed there (608.2h). Returns the copy; `None` if nothing
/// was copied. `targets`: what the copy targets instead of the original's
/// targets (707.10d-e).
fn copy_spell(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    id: ObjectId,
    copier: PlayerId,
    except: &crate::ability::CopyExceptions,
    targets: Option<Vec<Target>>,
) -> Option<ObjectId> {
    let entry = entry_to_copy(s, ctx, id).filter(|e| e.is_spell())?;
    let original = s
        .object(id)
        .filter(|o| o.zone == Zone::Stack)
        .or_else(|| s.last_known.get(&id).map(|o| &**o))?
        .clone();
    // Rule 113.6g: "this spell can't be copied".
    if s.object(id).is_some() && cant_be_copied(s, id) {
        return None;
    }
    // Rules 707.10 / 707.9b: the copy's copiable values, with the
    // effect's exceptions ("except the copy isn't legendary").
    let mut card = (*original.copiable_values()).clone();
    let _ = zones::copy_with_exceptions(&mut card, &original.card, except, &|c| c.types.clone());
    let copy = s.new_object(card, copier, Zone::Stack);
    if let Some(obj) = s.object_mut(copy) {
        obj.controller = copier;
        obj.is_copy = true;
        obj.x = original.x;
        obj.kicked = original.kicked;
        obj.kicked_with = original.kicked_with;
        // Rule 707.10: the copy copies the choices made for its
        // additional and alternative costs.
        obj.costs_paid = original.costs_paid.clone();
        obj.alternative_cost_paid = original.alternative_cost_paid;
        // Rule 702.190b: its sneak cost was paid too, by returning the same
        // creature.
        obj.enters_attacking = original.enters_attacking;
        obj.chosen_creature_type = original.chosen_creature_type.clone();
        // Rule 702.103c: a copy of a bestowed Aura spell is bestowed.
        obj.bestowed = original.bestowed;
        // Rule 702.140a: and one of a mutating creature spell is mutating.
        obj.mutating = original.mutating;
    }
    copied_too(s, ctx, copy);
    s.log(msg!(
        "log-copies",
        player = s.player_arg(copier),
        card = original.name_arg()
    ));
    s.stack.push(StackEntry {
        source_transformations: None,
        source_found: None,
        granted_by: None,
        text: None,
        created_by: None,
        trigger_batch: None,
        controller: copier,
        source: StackSource::Spell(copy),
        target_specs: entry.target_specs,
        targets: targets.unwrap_or(entry.targets),
        extra_targets: entry.extra_targets,
        roles: entry.roles,
        x: entry.x,
        kicked: entry.kicked,
        mode: entry.mode,
        modes: entry.modes,
        event_amount: entry.event_amount,
        event_excess: entry.event_excess,
        event_mana: entry.event_mana.clone(),
        votes: entry.votes.clone(),
        event_counters: entry.event_counters.clone(),
        flashback: false,
        sacrificed_for_cost: entry.sacrificed_for_cost,
        ability_index: None,
        ability_identity: None,
        ability_id: None,
        triggered: false,
        loyalty: false,
        mana_spent: vec![],
        mana_spent_snow: vec![],
        mana_spent_sources: vec![],
        cant_be_copied: false,
        backup: false,
        triggering_targets: None,
        durations_begun: Vec::new(),
    });
    // Rule 707.10: the copy was put onto the stack ("whenever you cast or
    // copy", 207.2c).
    triggers::fire(
        s,
        crate::event::GameEvent::SpellCopied {
            spell: copy,
            controller: copier,
            original: Some(id),
        },
    );
    triggers::fire_put_on_stack(s, copy);
    Some(copy)
}

/// Rule 707.10c: the question which new targets the copy just put onto the
/// stack gets, if it has any.
fn new_targets_of_copy(s: &GameState) -> Option<EffectChoice> {
    let at = s.stack.len().checked_sub(1)?;
    targets::new_targets(s, at, targets::settled_specs(&s.stack[at]), false, true)
}

/// Rules 707.10d / 707.10e: the targets of a copy of `entry` that targets
/// only `new`: `new` for each of the original's; `None` if `new` isn't a
/// legal target for each instance of the word "target", for `chooser`
/// (judged with the original as the source, whose characteristics the copy
/// has).
fn targeting_only(
    s: &GameState,
    entry: &StackEntry,
    chooser: PlayerId,
    new: Target,
) -> Option<Vec<Target>> {
    let targets: Vec<Target> = entry
        .targets
        .iter()
        .map(|t| match t {
            Target::Unchosen => Target::Unchosen,
            _ => new,
        })
        .collect();
    let source = entry.source_object();
    let specs = targets::settled_specs(entry);
    let mut target_ctx = ResolutionContext::new(chooser, source);
    target_ctx.x = entry.x;
    target_ctx.event_amount = entry.event_amount;
    let legal = targets::validate_targets(
        s,
        &specs,
        &targets,
        chooser,
        Some(source),
        entry.targeted_by(),
    )
    .is_ok()
        && targets::check_target_set(s, &specs, &targets, &target_ctx).is_ok();
    legal.then_some(targets)
}

/// Rule 701.6a: counters the spell or ability `id` on the stack (an
/// ability by its `ability_id`); returns whether it was countered. Rule
/// 701.6b: costs paid for it aren't refunded. A countered spell's card is
/// `Objects::LastMoved` for later instructions (rule 400.7j).
fn counter_on_stack(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
    id: ObjectId,
    instead: Option<(&crate::target::ObjectFilter, CounteredDestination)>,
) -> bool {
    if let Some(pos) = s.stack.iter().position(|e| e.ability_id == Some(id)) {
        // Rule 101.2: "abilities can't be countered" wins.
        if abilities_cant_be_countered(s) {
            s.log(msg!(
                "log-cant-be-countered",
                card = s.entry_name(&s.stack[pos])
            ));
            return false;
        }
        // Rule 701.6a: a countered ability is removed from the stack
        // (no refund of its costs, 701.6b); it does nothing.
        let entry = s.stack.remove(pos);
        s.left_stack.push(entry.clone());
        s.log(msg!("log-countered", card = s.entry_name(&entry)));
        // Rule 701.20a: cards revealed to activate it stop being revealed.
        crate::visibility::spell_left_stack(s, id);
        // Rule 608.2h: "if an ability of [a permanent] is countered this
        // way" (`Objects::CounteredAbilitySources`).
        ctx.countered.push(entry);
        return true;
    }
    if cant_be_countered(s, id, ctx) {
        s.log(msg!("log-cant-be-countered", card = s.name_arg(id)));
        return false;
    }
    let Some(pos) = s
        .stack
        .iter()
        .position(|e| matches!(e.source, StackSource::Spell(x) if x == id))
    else {
        return false;
    };
    // Rule 614.1a: "if a spell or ability you control would counter a
    // spell, instead [effect]": the spell isn't countered; the effect is
    // followed as part of this resolution, which then goes on.
    if let Some(rctx_effect) = countering_replaced(s, ctx.controller, id) {
        let (effect, rctx) = rctx_effect;
        queue.push_front(Effect::InContext {
            ctx: Box::new(rctx),
            effect: Box::new(effect),
        });
        return false;
    }
    // Rule 701.6a: a countered spell goes to its owner's graveyard (or
    // exile, for flashback: 702.34a).
    let flashback = s.stack[pos].flashback;
    // Rule 614.1a: "if a [permanent] spell is countered this way, [put it
    // somewhere] instead", judged by the spell.
    let instead = instead
        .filter(|(f, _)| targets::object_matches(s, f, id, Asker::of(ctx)))
        .map(|(_, to)| to);
    // Rule 608.2h: "the spell countered this way" as it last was.
    let entry = s.take_spell_entry(id).expect("the spell is on the stack");
    ctx.countered.push(entry);
    s.log(msg!("log-countered", card = s.name_arg(id)));
    match instead {
        // Rule 702.34a: a flashback spell is exiled wherever it would go.
        _ if flashback => leave_stack(s, id, flashback),
        Some(CounteredDestination::Exile) => {
            s.log(msg!("log-exiled-instead", card = s.name_arg(id)));
            zones::move_object(s, id, Zone::Exile);
        }
        Some(CounteredDestination::TopOfLibrary) => {
            s.log(msg!("log-goes-on-top-instead", card = s.name_arg(id)));
            let owner = s.object(id).map(|o| o.owner).unwrap_or(ctx.controller);
            zones::move_object(s, id, Zone::Library(owner));
        }
        Some(CounteredDestination::BottomOfLibrary) => {
            s.log(msg!("log-bottom-of-library-instead", card = s.name_arg(id)));
            zones::move_to_library_bottom(s, id);
        }
        Some(CounteredDestination::OwnersHand) => {
            s.log(msg!("log-to-hand-instead", card = s.name_arg(id)));
            let owner = s.object(id).map(|o| o.owner).unwrap_or(ctx.controller);
            zones::move_object(s, id, Zone::Hand(owner));
        }
        Some(CounteredDestination::BattlefieldUnderYourControl) => {
            s.log(msg!("log-onto-battlefield-instead", card = s.name_arg(id)));
            zones::move_to_battlefield(s, id, ctx.controller, false);
        }
        None => leave_stack(s, id, flashback),
    }
    // Rule 400.7j: later instructions find the card the countered spell
    // became ("that card"); the target stays the spell as it last existed
    // ("the mana spent to cast that spell", 608.2h).
    let card = s.current_id(id);
    moved(s, ctx, card.into_iter().collect());
    // Rule 603.10e: "whenever ... counters a spell" looks back at the spell
    // as it was on the stack (a copy too, which is no card now).
    triggers::fire(
        s,
        crate::event::GameEvent::SpellCountered {
            spell: id,
            by: ctx.controller,
        },
    );
    true
}

/// Rules 614.1a / 616.1: the replacement effect that replaces countering the
/// spell `id` by a spell or ability `by` controls ("if a spell or ability you
/// control would counter a spell, instead ...",
/// `ProposedEvent::SpellCountered`), in the order the spell's controller
/// would choose (the earliest timestamp by default): its effect, with the
/// context it's followed in (its controller and source, the spell as
/// `Objects::Triggering`).
fn countering_replaced(
    s: &mut GameState,
    by: PlayerId,
    id: ObjectId,
) -> Option<(Effect, ResolutionContext)> {
    let chooser = s.object(id).map(|o| o.controller)?;
    let mut replaced: Option<(Effect, ResolutionContext)> = None;
    crate::engine::replacement::apply_all(
        s,
        &mut replaced,
        chooser,
        Target::Object(id),
        |s, _| msg!("replacement-event-countered", card = s.name_arg(id)),
        |s, replaced| {
            if replaced.is_some() {
                return vec![];
            }
            crate::engine::replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::SpellCountered { .. })
            })
            .into_iter()
            .filter_map(|(src, index, st)| match st {
                StaticAbility::Replace {
                    event: ProposedEvent::SpellCountered { by: who, what, .. },
                    instead: Instead::Effect(effect),
                } if GameState::who_ok(who.for_source(s, src.id), by, src.controller)
                    && targets::object_matches(
                        s,
                        &what,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    ) =>
                {
                    Some(
                        crate::engine::replacement::Applicable::of_static(
                            src,
                            index,
                            (*effect, src.controller, src.id),
                        )
                        .with_side_effects(true),
                    )
                }
                _ => None,
            })
            .collect()
        },
        |s, replaced, (effect, controller, source)| {
            s.log(msg!(
                "log-not-countered-effect-instead",
                card = s.name_arg(id),
                source = s.name_arg(source)
            ));
            let mut rctx = ResolutionContext::new(controller, source);
            rctx.roles = crate::state::Roles::about(Target::Object(id));
            *replaced = Some((effect, rctx));
        },
    );
    replaced
}

/// "Can't be countered": from the spell's own text (rule 113.6g: it
/// functions on the stack) or a permanent's static ability about spells
/// like it.
/// Rule 101.2: a permanent's "abilities can't be countered".
fn abilities_cant_be_countered(s: &GameState) -> bool {
    s.cant_happen(|event, _| matches!(event, ProposedEvent::AbilityCountered))
}
