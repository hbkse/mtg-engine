//! What happens to a permanent where it is: tapped, turned, attached, phased, and changed
//! in what it is, what it has and who controls it.

use super::super::Progress;
use super::super::context::{amount, matching, moved, object_ids, players};
use super::{
    add_continuous, add_continuous_with, attach, attach_to_a_player, continuous_on, for_as_long_as,
    grant_until_end_of_turn, originals_to_copy, put_counters, this_ability,
};
use crate::ability::Ability;
use crate::card::CardDefinition;
use crate::effect::{Amount, Effect, Objects};
use crate::engine::{control, status, targets, zones};
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mechanics::double_faced;
use crate::stack::StackSource;
use crate::state::{ContinuousEffectKind, Duration, EffectChoice, GameState, ResolutionContext};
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
        // Rules 608.2d / 105.1: "choose a color".
        // Rule 607.2: the source remembers what was chosen last, while it's
        // the object that chose it (400.7).
        Effect::AttachToPlayer(to) => {
            let mut attached = 0;
            for id in object_ids(s, ctx, &to.what) {
                attached += attach_as_instructed(s, ctx, id, to) as i32;
            }
            ctx.last_count = Some(attached);
        }
        // Rules 701.3a / 303.4j: one that can't enchant them stays where it
        // is; 701.3b: nor does one move that's already on them.
        Effect::AttachToThatPlayer { what, player } => {
            let Some(player) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            for id in object_ids(s, ctx, what) {
                if zones::can_enchant_player(s, id, player)
                    && s.object(id).and_then(|o| o.attached_to_player) != Some(player)
                {
                    zones::attach_to_player(s, id, player);
                }
            }
        }
        Effect::Tap(what) => {
            // Rule 701.26a: only an untapped permanent becomes tapped; those
            // are "tapped this way".
            let tap = object_ids(s, ctx, what);
            ctx.last_tapped = status::tap_and_untap(s, &tap, &[]);
        }
        Effect::Untap(what) => {
            let untap = object_ids(s, ctx, what);
            status::tap_and_untap(s, &[], &untap); // rule 701.26b
        }
        Effect::TapAndUntap { tap, untap } => {
            let tap = object_ids(s, ctx, tap);
            let untap = object_ids(s, ctx, untap);
            ctx.last_tapped = status::tap_and_untap(s, &tap, &untap);
        }
        // Rules 709.5f-g: the resolving player chooses which door (608.2d).
        Effect::ChangeDoor { what, change } => {
            let rooms = object_ids(s, ctx, what);
            let player = ctx.chooser.or(ctx.that_player).unwrap_or(ctx.controller);
            if let Some(choice) = crate::mechanics::room::change_doors(s, &rooms, *change, player) {
                queue.push_front(choice);
            }
        }
        Effect::UntapUpTo { filter, max } => {
            let candidates: Vec<ObjectId> = matching(s, ctx, filter)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.tapped))
                .collect();
            if candidates.is_empty() {
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.controller,
                choice: EffectChoice::Untap {
                    candidates,
                    max: *max as usize,
                    wanted: ctx.wanted(s, filter, ctx.controller),
                },
            };
        }
        Effect::TurnFaceUp(what) => {
            let ids = object_ids(s, ctx, what);
            // Rule 406.3: a card exiled face down turned face up stays the
            // same object, in exile, with its characteristics again.
            let (exiled, others): (Vec<ObjectId>, Vec<ObjectId>) = ids
                .into_iter()
                .partition(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Exile));
            let mut turned = vec![];
            for id in exiled {
                if s.object(id).is_some_and(|o| o.face_down) {
                    if let Some(o) = s.object_mut(id) {
                        o.face_down = false;
                    }
                    s.log(msg!("log-turned-face-up", card = s.name_arg(id)));
                }
                turned.push(id);
            }
            turned.extend(crate::mechanics::face_down::turn_face_up_by_effect(
                s,
                ctx.controller,
                &others,
            ));
            moved(s, ctx, turned);
        }
        // Rule 708.2a: a 2/2 creature unless the effect lists something.
        Effect::TurnFaceDown(what) => {
            let ids = object_ids(s, ctx, what);
            let kind = crate::mechanics::face_down::FaceDown::stated(2, 2, None);
            let turned = crate::mechanics::face_down::turn_face_down(s, &ids, kind);
            moved(s, ctx, turned);
        }
        Effect::TurnFaceDownAs { what, face_down } => {
            let ids = object_ids(s, ctx, what);
            let turned = crate::mechanics::face_down::turn_face_down(s, &ids, *face_down);
            moved(s, ctx, turned);
        }
        Effect::Meld { partner, tapped } => {
            let partner = object_ids(s, ctx, partner).first().copied();
            let melded = partner.and_then(|p| {
                crate::mechanics::meld::meld(s, ctx.source, p, ctx.controller, *tapped)
            });
            moved(s, ctx, melded.into_iter().collect());
        }
        Effect::Transform(what) | Effect::Convert(what) => {
            let mut turned = vec![];
            for id in object_ids(s, ctx, what) {
                // Rule 701.27g: guarded only for an ability of the
                // permanent transforming itself.
                let since = ctx.source_transformations.filter(|_| id == ctx.source);
                // Rule 701.27i: a permanent transforming by its own ability
                // applies its "as this transforms into" effects as part of
                // this resolution, so they can ask choices ("a creature
                // card exiled with it"); "this" in them is this source.
                if id == ctx.source {
                    if let Some(effects) = double_faced::transform_deferring(s, id, since) {
                        turned.push(id);
                        queue.push_front(Effect::FinishTransforming(id));
                        for e in effects.into_iter().rev() {
                            queue.push_front(e);
                        }
                    }
                } else {
                    if double_faced::transform(s, id, since) {
                        turned.push(id);
                    }
                }
            }
            // Rule 608.2c: "if you do", for later text to refer back to.
            ctx.tracked = turned;
        }
        Effect::Flip(what) => {
            for id in object_ids(s, ctx, what) {
                crate::mechanics::flip::flip(s, id);
            }
        }
        Effect::FinishTransforming(id) => double_faced::finish_transforming(s, *id),
        Effect::Pump {
            what,
            power,
            toughness,
        } => {
            // Rule 611.2c: the affected set is locked in as the effect begins;
            // 611.2d / 608.2h: so are the amounts (X is determined once,
            // now), each creature's computed for it where they say "its"
            // (`Objects::Affected`: 701.10b, "double the power and toughness
            // of each creature" gives each +X/+Y of its own). Every permanent
            // named gets the effect, a creature or not: a noncreature
            // Vehicle's applies once it becomes a creature (208.3a, 613.4c).
            let affected: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
                .collect();
            let outer = ctx.affected;
            let mut groups: Vec<((i32, i32), Vec<ObjectId>)> = vec![];
            for id in affected {
                ctx.affected = Some(id);
                let pt = (pump_change(s, ctx, power), pump_change(s, ctx, toughness));
                match groups.iter_mut().find(|(g, _)| *g == pt) {
                    Some((_, ids)) => ids.push(id),
                    None => groups.push((pt, vec![id])),
                }
            }
            ctx.affected = outer;
            for ((p, t), ids) in groups {
                for id in &ids {
                    s.log(msg!(
                        "log-pump",
                        card = s.name_arg(*id),
                        change = format!("{p:+}/{t:+}")
                    ));
                }
                add_continuous(
                    s,
                    ContinuousEffectKind::ModifyPowerToughness {
                        power: p,
                        toughness: t,
                    },
                    ids,
                );
            }
        }
        Effect::Continuous {
            what,
            kind,
            until_end_of_turn,
        } => {
            continuous_on(s, ctx, what, kind.clone(), *until_end_of_turn);
        }
        Effect::GainControl {
            what,
            player,
            until_end_of_turn,
        } => {
            let Some(to) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            // Rules 611.2a / 613.1b: with no stated duration, it lasts until
            // the end of the game; gaining control of what one already
            // controls is an effect too.
            let what = object_ids(s, ctx, what);
            let duration = if *until_end_of_turn {
                Duration::UntilEndOfTurn
            } else {
                Duration::Permanent
            };
            control::gain(s, &what, to, duration);
            ctx.tracked.extend(what);
        }
        Effect::Attach { what, to } => {
            // Rule 701.3a: each of them, in turn; "that many" /
            // "when one or more become attached this way" is how many did.
            let mut attached = 0;
            // Rule 702.6e: an equip planeswalker ability attaches as though
            // the planeswalker were a creature.
            let as_creature = crate::mechanics::equip::attaches_as_though_creature(
                s,
                ctx.source,
                ctx.ability_index,
            );
            // Rule 731.3c: "attach this to that creature" of the cards a
            // melded or merged permanent became: to one it can be attached
            // to (301.5c).
            let to = object_ids(s, ctx, to);
            for what in object_ids(s, ctx, what) {
                attached += to.iter().any(|to| attach(s, what, *to, as_creature)) as i32;
            }
            ctx.last_count = Some(attached);
        }
        // Rule 701.3d: each one it denotes that's attached to something.
        Effect::Unattach(what) => {
            let mut unattached = 0;
            for id in object_ids(s, ctx, what) {
                if s.object(id).is_some_and(|o| o.is_on_battlefield()) {
                    unattached += zones::unattach(s, id) as i32;
                }
            }
            ctx.last_count = Some(unattached);
        }
        // Rules 702.95a / 702.95c-d.
        Effect::Pair {
            first,
            second,
            optional,
        } => {
            let a = object_ids(s, ctx, first).first().copied();
            let b = object_ids(s, ctx, second).first().copied();
            if let (Some(a), Some(b)) = (a, b)
                && crate::mechanics::soulbond::can_pair(s, a, b, ctx.controller)
            {
                if *optional {
                    queue.push_front(Effect::Optional {
                        effect: Box::new(Effect::Pair {
                            first: first.clone(),
                            second: second.clone(),
                            optional: false,
                        }),
                    });
                } else {
                    crate::mechanics::soulbond::pair(s, a, b, ctx.controller);
                }
            }
        }
        Effect::ChangeTextWords {
            what,
            words,
            until_end_of_turn,
        } => {
            let affected = object_ids(s, ctx, what);
            if !affected.is_empty() {
                return Progress::Pause {
                    player: ctx.controller,
                    choice: EffectChoice::ChangeText {
                        affected,
                        options: words.map_or_else(
                            crate::effect::TextWord::all_replacements,
                            crate::effect::TextWord::replacements_of,
                        ),
                        // Rule 611.2a: "until end of turn".
                        until_end_of_turn: *until_end_of_turn,
                    },
                };
            }
        }
        Effect::ChangeCreatureTypeText { what, not_to, to } => {
            let affected = object_ids(s, ctx, what);
            if !affected.is_empty() {
                return Progress::Pause {
                    player: ctx.controller,
                    choice: EffectChoice::ChangeCreatureType {
                        affected,
                        from: None,
                        not_to: not_to.clone(),
                        to: to.clone(),
                    },
                };
            }
        }
        Effect::BecomeCopy {
            what,
            of,
            except,
            keep_this_ability,
            until_end_of_turn,
        } => {
            let Some((target, look_back)) = originals_to_copy(s, ctx, of).first().copied() else {
                return Progress::Continue;
            };
            // Rule 707.8: the face that's up, not the double-faced card;
            // rule 707.2: the copiable values as they are now (a card in
            // exile included: "a copy of the exiled card"). Rule 608.2h: an
            // object that has left its zone (a spell countered while the
            // ability waited, a creature this exiled) is copied as it last
            // existed.
            let copied = if except.of_card {
                s.card_it_is(target).map(|card| card.face_copy())
            } else {
                let now = s.object(target);
                match look_back {
                    true => s.last_known_object(target),
                    false => now.or_else(|| s.last_known.get(&target).map(|o| &**o)),
                }
                .map(|o| o.copiable_values().face_copy())
            };
            let Some(copied) = copied else {
                return Progress::Continue;
            };
            let copied_name = if except.of_card {
                Arg::name(copied.name.clone())
            } else {
                s.name_arg(target)
            };
            // Rule 707.9a: "and it has this ability": the resolving ability.
            let mut except = except.computed(|a| amount(s, ctx, a));
            if *keep_this_ability {
                except.add_abilities.extend(this_ability(s, ctx));
            }
            let copiers: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
                .collect();
            for id in copiers {
                let me = s.object(id).unwrap();
                // Rule 707.4: it copies the other object's copiable values
                // (707.2, the object's `card`) while remaining the same
                // object; what it really is stays `original_card`.
                let own = me.original_card.clone().unwrap_or_else(|| me.card.clone());
                let mut card = copied.clone();
                // Rules 707.9b / 719.3b: exceptions about its own values
                // read them (prototyped, if it was cast so).
                let own_values = crate::mechanics::prototype::own_values(me);
                let types = |c: &CardDefinition| zones::permanent_types_as(s, id, c);
                let mut extra =
                    zones::copy_with_exceptions(&mut card, &own_values, &except, &types);
                extra.extend(zones::copied_object_counters(
                    s,
                    &except,
                    target,
                    id,
                    ctx.controller,
                ));
                s.log(msg!(
                    "log-becomes-copy",
                    card = s.name_arg(id),
                    copied = copied_name.clone()
                ));
                // Rule 611.2a: "until end of turn" (or the duration a
                // wrapping effect gives it, 611.2b): what it was comes back
                // as the effect ends (514.2).
                // One with no duration is recorded over one that will end, so
                // that it still decides then (613.7).
                let over_another = s.continuous_effects.iter().any(|e| {
                    e.affected.first() == Some(&id)
                        && matches!(e.kind, ContinuousEffectKind::CopyEnds { .. })
                });
                // Rules 607.5a / 707.6: no choice was made for the abilities
                // it copies, so what they refer to is undefined.
                let choices = targets::set_aside_choices(s, id);
                if *until_end_of_turn || over_another {
                    let me = s.object(id).unwrap();
                    let kind = crate::mechanics::merge::copy_ends(me, choices);
                    let duration = if *until_end_of_turn {
                        Duration::UntilEndOfTurn
                    } else {
                        Duration::Permanent
                    };
                    add_continuous_with(s, kind, vec![id], duration);
                }
                let me = s.object_mut(id).unwrap();
                me.card = card.into();
                me.original_card = Some(own);
                // Rule 110.5c: a flipped permanent stays flipped.
                me.set_half();
                crate::mechanics::merge::became_a_copy(me);
                zones::copied_as_it_enters(s, id);
                for (counter, n) in extra {
                    put_counters(s, id, &counter, n, ctx.controller);
                }
            }
        }
        Effect::ExchangeControl { a, b } => {
            // Rules 701.12a-b: all must be there, `a` under one player's
            // control and `b` under another's, or nothing happens.
            let a = object_ids(s, ctx, a);
            let b = object_ids(s, ctx, b);
            // A permanent, or a spell on the stack ("exchange control of
            // this creature and that spell"; rule 110.2b: the permanent a
            // spell becomes is its controller's).
            let there = |id: ObjectId| {
                s.object(id).filter(|o| {
                    o.is_on_battlefield()
                        || s.stack
                            .iter()
                            .any(|e| matches!(e.source, StackSource::Spell(x) if x == id))
                })
            };
            // Rule 701.12b: "if those permanents are exchanged this way" is
            // `Amount::LastCount` 1.
            ctx.last_count = Some(0);
            let holder = |of: &[ObjectId]| {
                let mut held = of.iter().map(|id| there(*id).map(|o| o.controller));
                let first = held.next()??;
                held.all(|c| c == Some(first)).then_some(first)
            };
            if let (Some(ca), Some(cb)) = (holder(&a), holder(&b))
                && ca != cb
            {
                control::exchange(s, &a, &b);
                ctx.last_count = Some(1);
            }
        }
        // Rules 612.5 / 701.12h: each gets the other's rules text as it was.
        Effect::ExchangeTextBoxes { a, b } => {
            let there = |of| {
                object_ids(s, ctx, of)
                    .first()
                    .copied()
                    .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
            };
            // Rule 701.12a: all of the exchange or none of it.
            if let (Some(a), Some(b)) = (there(a), there(b))
                && a != b
                && let (Some(of_a), Some(of_b)) = (
                    crate::layers::rules_text(s, a),
                    crate::layers::rules_text(s, b),
                )
            {
                s.log(msg!(
                    "log-exchanges-text-boxes",
                    first = s.name_arg(a),
                    second = s.name_arg(b)
                ));
                for (id, text) in [(a, of_b), (b, of_a)] {
                    add_continuous_with(s, text, vec![id], Duration::Permanent);
                }
            }
        }
        Effect::GrantPlayerAbilities {
            player,
            abilities,
            about,
        } => {
            // Rule 611.2c: the objects it's about, if it names any.
            let mut its_objects = vec![];
            if let Some(what) = about {
                its_objects = object_ids(s, ctx, what);
                its_objects.retain(|id| s.objects.contains_key(id));
                if its_objects.is_empty() {
                    return Progress::Continue;
                }
            }
            // Rules 115.1 / 608.2h: "target player", "that creature",
            // "where X is ...", "the color of your choice" in them are fixed
            // as this resolves.
            let mut abilities = ctx.capture(s, abilities);
            for a in &mut abilities {
                a.name_source(ctx.source);
            }
            // Rule 113.1b: each player it names has them ("you" in them).
            for p in players(s, ctx, *player) {
                let id = crate::engine::zones::grant_player_abilities(
                    s,
                    p,
                    abilities.clone(),
                    its_objects.clone(),
                );
                // "X" in them is this resolution's (107.3), and so are the
                // targets (115.1).
                if let Some(o) = s.object_mut(id) {
                    o.x = ctx.x;
                    o.kept_targets = ctx.chosen_targets().to_vec();
                }
            }
        }
        Effect::GainActivatedAbilities {
            what,
            from,
            any_color_from,
        } => {
            let from = object_ids(s, ctx, from).first().copied();
            let Some(chars) = from.and_then(|id| s.characteristics_arc(id)) else {
                return Progress::Continue;
            };
            let gained: Vec<Ability> = chars
                .abilities
                .iter()
                .filter_map(|a| {
                    let form = crate::mechanics::as_activated(a, &chars)?;
                    Some(match any_color_from {
                        None => a.clone(),
                        // Rule 609.4b: how these ones may be paid for.
                        Some(color) => Ability::Activated(crate::ability::ActivatedAbility {
                            any_color_from: Some(*color),
                            ..form
                        }),
                    })
                })
                .collect();
            for id in object_ids(s, ctx, what) {
                for a in &gained {
                    grant_until_end_of_turn(s, id, a.clone());
                }
            }
        }
        Effect::PhaseOut {
            what,
            cant_phase_in,
        } => {
            let ids = object_ids(s, ctx, what);
            let block = match cant_phase_in {
                None => None,
                Some(crate::effect::CantPhaseIn::UntilEndOfYourNextTurn) => {
                    Some(Duration::UntilEndOfYourNextTurn {
                        player: ctx.controller,
                        turn: s.turn.number,
                    })
                }
                // Rule 611.2b: a duration that never starts does nothing.
                Some(crate::effect::CantPhaseIn::ForAsLongAs(condition)) => {
                    for_as_long_as(s, ctx, condition).filter(|d| zones::duration_holds(s, d))
                }
            };
            crate::mechanics::phasing::phase_out(s, &ids, block);
        }
        Effect::PhaseOutUntilSourceLeaves { what, tapped } => {
            let ids = object_ids(s, ctx, what);
            crate::mechanics::phasing::phase_out_until_leaves(s, &ids, ctx.source, *tapped);
        }
        Effect::PhaseInAndOut {
            phase_in,
            phase_out,
        } => {
            let out = object_ids(s, ctx, phase_out);
            let back = crate::mechanics::phasing::phased_out_matching(s, ctx, phase_in);
            crate::mechanics::phasing::phase(s, &back, &out, crate::mechanics::phasing::Hold::None);
        }
        Effect::SetBasePowerToughness {
            what,
            power,
            toughness,
            until_end_of_turn,
        } => {
            // Rule 613.4b: the values are locked in as the effect begins;
            // a value the effect doesn't set is left alone.
            let p = power.as_ref().map(|a| amount(s, ctx, a));
            let t = toughness.as_ref().map(|a| amount(s, ctx, a));
            let changes = match (p, t) {
                (Some(p), Some(t)) => crate::effect::CharacteristicChanges {
                    set_base_pt: Some((p, t)),
                    ..Default::default()
                },
                (p, t) => crate::effect::CharacteristicChanges {
                    set_base_power: p,
                    set_base_toughness: t,
                    ..Default::default()
                },
            };
            continuous_on(
                s,
                ctx,
                what,
                ContinuousEffectKind::Characteristics(changes),
                *until_end_of_turn,
            );
        }
        Effect::TapAnyNumber { filter } => {
            let candidates: Vec<ObjectId> = matching(s, ctx, filter)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| !o.tapped))
                .collect();
            ctx.last_count = Some(0);
            if !candidates.is_empty() {
                return Progress::Pause {
                    player: ctx.controller,
                    choice: EffectChoice::TapAnyNumber {
                        candidates,
                        wanted: ctx.wanted(s, filter, ctx.controller),
                    },
                };
            }
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rules 701.3a / 702.5d: as `to` instructs, the Aura `aura` becomes
/// attached to a player who qualifies and whom it can enchant. Returns
/// whether it did: 701.3b: attaching it to the player it's already attached
/// to does nothing.
fn attach_as_instructed(
    s: &mut GameState,
    ctx: &ResolutionContext,
    aura: ObjectId,
    to: &crate::effect::PlayerToEnchant,
) -> bool {
    let now = s.object(aura).and_then(|o| o.attached_to_player);
    let mut candidates: Vec<PlayerId> = s
        .players
        .iter()
        .map(|p| p.id)
        .filter(|p| GameState::who_ok(to.to, *p, ctx.controller))
        .filter(|p| !(to.another && now == Some(*p)))
        .filter(|p| zones::can_enchant_player(s, aura, *p))
        .collect();
    if to.at_random && candidates.len() > 1 {
        candidates = vec![candidates[s.rng.below(candidates.len() as u64) as usize]];
    }
    let chooser = ctx.chooser.or(ctx.performer).unwrap_or(ctx.controller);
    attach_to_a_player(s, aura, chooser, &candidates).is_some_and(|p| now != Some(p))
}

/// Rule 107.1b: how much "+X" or "-X" changes a power or toughness. An X
/// read off an object ("where X is its power") or worked out ("-X/-X, where
/// X is 7 minus ...": `Amount::Scaled` by -1) is 0 when it's negative,
/// except in doubling (701.10c), which reads each creature's own value
/// (`Objects::Affected`, `Effect::double_power`).
fn pump_change(s: &GameState, ctx: &ResolutionContext, change: &Amount) -> i32 {
    match change {
        Amount::Quantity {
            of: Objects::Affected,
            ..
        } => amount(s, ctx, change),
        Amount::Quantity { .. } | Amount::Aggregate { .. } => amount(s, ctx, change).max(0),
        Amount::Scaled(x, times) => {
            let x = match x.as_ref() {
                Amount::Minus(..) | Amount::Plus(..) => amount(s, ctx, x).max(0),
                x => pump_change(s, ctx, x),
            };
            x * times
        }
        _ => amount(s, ctx, change),
    }
}
