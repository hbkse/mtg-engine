//! Objects that change zones: sacrificed, destroyed, exiled, returned, and put onto the
//! battlefield, as what and how.

use super::super::context::{
    amount, cards_to_move, follow_target, moved, object_ids, objects_as_known,
    per_instructed_player, per_player, players,
};
use super::super::{Progress, leave_stack, take_spell_off_stack};
use super::{begin_simultaneous, guessed_or_made_piles, link_to_source, player_sacrifices};
use crate::effect::{
    CardDestination, Effect, EntersAttachedTo, Objects, PlayerRef, RestDestination,
};
use crate::engine::asker::Asker;
use crate::engine::{targets, triggers, zones};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mechanics::double_faced;
use crate::mechanics::face_down::FaceDown;
use crate::object::CounterKind;
use crate::state::{EffectChoice, GameState, ResolutionContext};
use crate::target::{ObjectFilter, Target};
use crate::visibility::RevealEnds;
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
        Effect::PlayerSacrifices {
            player,
            filter,
            count,
        } => {
            // Rule 101.4: each player chooses in APNAP order, then the
            // permanents are all sacrificed at once.
            begin_simultaneous(s, ctx, *player, crate::state::SimultaneousAction::Sacrifice);
            let Some(p) =
                per_instructed_player(s, ctx, *player, queue, |p| Effect::PlayerSacrifices {
                    player: PlayerRef::Specific(p),
                    filter: filter.clone(),
                    count: count.clone(),
                })
            else {
                return Progress::Continue;
            };
            let count = amount(s, ctx, count).max(0) as usize;
            if count == 0 {
                player_sacrifices(s, ctx, p, vec![]);
                return Progress::Continue;
            }
            // Rule 701.21a: a player sacrifices only permanents they control;
            // 101.2: not one that can't be sacrificed.
            let candidates: Vec<ObjectId> =
                targets::matching_objects(s, filter, Asker::of(ctx).as_player(p))
                    .into_iter()
                    .filter(|id| s.object(*id).is_some_and(|o| o.controller == p))
                    .filter(|id| !s.cant_be_sacrificed(*id))
                    .collect();
            if candidates.len() <= count {
                player_sacrifices(s, ctx, p, candidates);
            } else {
                return Progress::Pause {
                    player: p,
                    choice: EffectChoice::Sacrifice {
                        count,
                        candidates,
                        optional: false,
                        then: None,
                        otherwise: None,
                        wanted: ctx.wanted(s, filter, p),
                    },
                };
            }
        }
        Effect::Sacrifice { what, player } => {
            // Rule 701.21a: a player can sacrifice only a permanent they
            // control; the instructed players skip the others.
            let instructed = player.map(|p| players(s, ctx, p));
            let what = object_ids(s, ctx, what);
            // Rule 608.2c: only what this instruction sacrifices is "that
            // creature" afterwards.
            ctx.last_sacrificed = None;
            let mut gone = vec![];
            // Rule 101.2: judged before any of them leaves.
            let (stay, what): (Vec<_>, Vec<_>) =
                what.into_iter().partition(|id| s.cant_be_sacrificed(*id));
            for id in stay {
                s.log(msg!("log-cant-be-sacrificed", card = s.name_arg(id)));
            }
            for id in what {
                if let Some(instructed) = &instructed
                    && !s
                        .object(id)
                        .is_some_and(|o| instructed.contains(&o.controller))
                {
                    continue;
                }
                if let Some(new) = zones::sacrifice(s, id) {
                    ctx.last_sacrificed = Some(new);
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::Destroy(what) => {
            // Rule 701.8: all destroyed simultaneously (collected first).
            let mut gone = vec![];
            for id in zones::regenerating_last(s, object_ids(s, ctx, what)) {
                if let Some(new) = zones::destroy_by_effect(s, id) {
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::Exile {
            what,
            until_source_leaves,
        } => {
            // Rule 701.13a: exile from whatever zone it's in. Later
            // instructions about "that card" find it in exile (400.7j).
            let mut gone = vec![];
            // Rule 400.7j: "[exile] the creatures sacrificed this way" finds
            // the cards the cost's permanents became.
            let ids = match what {
                Objects::PermanentsPaidForCost => ctx.paid_for_cost.clone(),
                _ => cards_to_move(s, ctx, what),
            };
            for id in exilable(s, ids) {
                if *until_source_leaves
                    && !s.object(ctx.source).is_some_and(|o| o.is_on_battlefield())
                {
                    // Rules 610.3a-b: "until this leaves the battlefield"
                    // when it already has (after the spell or ability was
                    // put on the stack or triggered): the object doesn't
                    // move. The source's id is gone even if the card came
                    // back, since that is a new object (400.7).
                    continue;
                }
                s.log(msg!("log-exiled", card = s.name_arg(id)));
                // Rule 405.1: a spell exiled from the stack takes its stack
                // entry with it (it isn't countered, 701.6a).
                take_spell_off_stack(s, id);
                if let Some(new) = zones::move_object(s, id, Zone::Exile) {
                    follow_target(ctx, what, id, new);
                    // Rule 713.8c: both cards of a melded permanent.
                    let cards = crate::mechanics::meld::with_other_melded_cards(s, vec![new]);
                    if *until_source_leaves && let Some(src) = s.object_mut(ctx.source) {
                        src.exiled_until_leaves.extend(cards);
                    }
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::ExileUntilLeaves { what, until } => {
            // Rule 610.3: the permanent whose leaving returns them, on the
            // battlefield now; 610.3a: if it has already left, nothing is
            // exiled.
            let host = object_ids(s, ctx, until)
                .first()
                .copied()
                .filter(|h| s.object(*h).is_some_and(|o| o.is_on_battlefield()));
            let Some(host) = host else {
                moved(s, ctx, vec![]);
                return Progress::Continue;
            };
            let mut gone = vec![];
            let ids = cards_to_move(s, ctx, what);
            for id in exilable(s, ids) {
                s.log(msg!("log-exiled", card = s.name_arg(id)));
                take_spell_off_stack(s, id);
                if let Some(new) = zones::move_object(s, id, Zone::Exile) {
                    follow_target(ctx, what, id, new);
                    let cards = crate::mechanics::meld::with_other_melded_cards(s, vec![new]);
                    if let Some(h) = s.object_mut(host) {
                        h.exiled_until_leaves.extend(cards);
                    }
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::ExileUntilEvent { what, until } => {
            let mut gone = vec![];
            for id in cards_to_move(s, ctx, what) {
                s.log(msg!("log-exiled", card = s.name_arg(id)));
                take_spell_off_stack(s, id);
                if let Some(new) = zones::move_object(s, id, Zone::Exile) {
                    follow_target(ctx, what, id, new);
                    let cards = crate::mechanics::meld::with_other_melded_cards(s, vec![new]);
                    s.exiled_until.push(crate::state::ExiledUntil {
                        cards,
                        until: until.clone(),
                        source: ctx.source,
                        controller: ctx.controller,
                    });
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::ExileFaceDown(what) | Effect::ExileFaceDownWithSource(what) => {
            // Rules 406.3 / 406.3a: exiled face down, the card has no
            // characteristics while it stays there; any zone change makes
            // it a new, face-up object (400.7).
            let with_source = matches!(effect, Effect::ExileFaceDownWithSource(_));
            let mut gone = vec![];
            for id in cards_to_move(s, ctx, what) {
                // Rule 406.3: the player instructed or allowed to look at
                // the card in a hidden zone (a library card they looked
                // at, a hand an effect showed them) and exiling it face
                // down may keep looking at it while it remains exiled; not
                // for having seen their own hand (no player may look at a
                // hand exiled face down), nor a public card.
                let looked = s
                    .object(id)
                    .is_some_and(|o| matches!(o.zone, Zone::Hand(_) | Zone::Library(_)))
                    && s.looked_at_by_instruction(id, ctx.controller);
                if let Some(new) = zones::exile_face_down(s, id) {
                    if looked {
                        crate::visibility::show(
                            s,
                            &[new],
                            Some(ctx.controller),
                            RevealEnds::LeavesZone,
                        );
                    }
                    // Rules 607.1 / 607.2a: the source remembers it for its
                    // linked ability.
                    if with_source {
                        // Rule 713.8c: both cards of a melded permanent.
                        let cards = crate::mechanics::meld::with_other_melded_cards(s, vec![new]);
                        link_to_source(s, ctx.source, |src| {
                            src.exiled_with.extend(cards.iter().copied())
                        });
                    }
                    gone.push(new);
                }
            }
            s.log(msg!("log-exiled-face-down", count = gone.len()));
            moved(s, ctx, gone);
        }
        Effect::ShufflePile(what) => {
            // Rule 406.3: once part of a pile that's shuffled, a face-down
            // card can't be looked at for having been looked at before.
            let mut pile = cards_to_move(s, ctx, what);
            if !pile.is_empty() {
                guessed_or_made_piles(s, ctx, ctx.controller);
            }
            s.rng.shuffle(&mut pile);
            for id in &pile {
                if let Some(o) = s.object_mut(*id).filter(|o| o.face_down) {
                    o.revealed
                        .retain(|r| r.until != RevealEnds::LeavesZone || r.to.is_none());
                }
            }
            s.log(msg!("log-face-down-pile-shuffled", count = pile.len()));
            moved(s, ctx, pile);
        }
        Effect::PutIntoGraveyard(what) => {
            let mut gone = vec![];
            for id in cards_to_move(s, ctx, what) {
                if let Some(owner) = s.object(id).map(|o| o.owner)
                    && let Some(new) = zones::move_object(s, id, Zone::Graveyard(owner))
                {
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::ExileWithSource(what) => {
            // Rules 607.1 / 607.2a: the source remembers the cards so its
            // linked ability can find "the exiled card".
            let mut gone = vec![];
            for id in cards_to_move(s, ctx, what) {
                s.log(msg!("log-exiled", card = s.name_arg(id)));
                // Rule 405.1: a spell exiled from the stack takes its stack
                // entry with it ("whenever a player casts ..., exile it").
                take_spell_off_stack(s, id);
                if let Some(new) = zones::move_object(s, id, Zone::Exile) {
                    // Rule 713.8c: both cards of a melded permanent.
                    let cards = crate::mechanics::meld::with_other_melded_cards(s, vec![new]);
                    link_to_source(s, ctx.source, |src| {
                        src.exiled_with.extend(cards.iter().copied());
                    });
                    ctx.follow(id, new);
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
            // Rule 611.2a: "until you exile another card with [this]".
            zones::end_lapsed_durations(s);
        }
        // Rules 603.6a / 603.10a / 614.12: the batch of permanents entering
        // stays open while `with` happens; `FinishEntering` closes it.
        Effect::AsOthersEnter { enter, with } => {
            s.simultaneous_entries.get_or_insert_default();
            queue.push_front(Effect::FinishEntering);
            queue.push_front((**with).clone());
            queue.push_front((**enter).clone());
        }
        Effect::FinishEntering => zones::finish_simultaneous_entries(s),
        Effect::ReturnToHand(what) => {
            let mut gone = vec![];
            for id in cards_to_move(s, ctx, what) {
                // "Return target spell to its owner's hand": the spell leaves
                // the stack (rule 405.1: the card was put there as it was
                // cast), its stack entry with it; 702.34a: a flashback spell
                // is exiled instead; 707.10a: a copy ceases to exist.
                if let Some(flashback) = take_spell_off_stack(s, id) {
                    let owner = s.object(id).map(|o| o.owner);
                    if flashback {
                        leave_stack(s, id, true);
                    } else if let Some(owner) = owner
                        && let Some(new) = zones::move_object(s, id, Zone::Hand(owner))
                    {
                        gone.push(new);
                    }
                    continue;
                }
                // From the battlefield, a graveyard, exile or a library
                // (a revealed card, "put that card into your hand"), a card
                // in the command zone (408.1), or the resolving spell itself
                // (rule 608.2n: "return [this card] to its owner's hand";
                // its entry has left the stack).
                let movable = |o: &crate::object::GameObject| {
                    o.is_on_battlefield()
                        || matches!(o.zone, Zone::Graveyard(_) | Zone::Exile | Zone::Library(_))
                        || o.is_card_in_command_zone()
                        || (o.zone == Zone::Stack && o.id == ctx.source)
                };
                if let Some(owner) = s.object(id).filter(|o| movable(o)).map(|o| o.owner)
                    && let Some(new) = zones::move_object(s, id, Zone::Hand(owner))
                {
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::PutIntoCommandZone(what) => {
            let mut gone = vec![];
            for id in object_ids(s, ctx, what) {
                // A spell or the resolving card isn't put there by any
                // effect; an emblem or a card already there stays.
                let movable = s
                    .object(id)
                    .is_some_and(|o| !matches!(o.zone, Zone::Stack | Zone::Command));
                if movable && let Some(new) = zones::move_object(s, id, Zone::Command) {
                    gone.push(new);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::PutOntoBattlefield {
            what,
            owner_controls,
            tapped,
            counters,
            under,
            attached_to,
        } => {
            // Rule 305.4: a land put onto the battlefield this way isn't
            // played, so it doesn't count toward the turn's land plays.
            // The number of counters is computed before anything moves
            // (608.2h); cards come from graveyards or exile, never from the
            // battlefield, the stack or hidden zones except by "this card".
            let n: Vec<(CounterKind, u32)> = counters
                .iter()
                .map(|(kind, count)| (kind.clone(), amount(s, ctx, count).max(0) as u32))
                .collect();
            let mut arrived = vec![];
            let ids = cards_to_move(s, ctx, what);
            // Rules 603.6a / 614.12: several put onto the battlefield at
            // once enter simultaneously: each sees the others enter, and
            // none gets the others' "enters with" effects.
            let together = ids.len() > 1 && s.simultaneous_entries.is_none();
            if together {
                s.simultaneous_entries = Some(vec![]);
            }
            for id in ids {
                let Some(obj) = s.object(id) else { continue };
                // Rule 408.3: a commander too, from the command zone.
                let from = matches!(
                    obj.zone,
                    Zone::Graveyard(_) | Zone::Exile | Zone::Hand(_) | Zone::Library(_)
                );
                if !from && !s.card_in_command_zone(id) {
                    continue;
                }
                // Rule 110.2a: under the effect's controller's control
                // unless it says otherwise.
                let controller = match under {
                    Some(player) => match players(s, ctx, *player).first() {
                        Some(p) => *p,
                        None => continue,
                    },
                    None if *owner_controls => obj.owner,
                    None => ctx.controller,
                };
                let is_aura = targets::enchant_filter_of(s, id).is_some();
                // Rule 303.4f: "attached to [object]": the effect specifies
                // what it's attached to (an Aura that can't legally enchant
                // it stays where it is, 303.4i). For an Aura, "attached to a
                // [filter]" (`Matching`) is one of those its controller
                // chooses as it enters (303.4g: with none, it stays).
                let among = match attached_to {
                    Some(Objects::Matching(f)) if is_aura => Some(ctx.capture(s, f)),
                    // The cards of a melded creature (713.8c) or the like:
                    // one of them that it can enchant.
                    Some(o) if is_aura => {
                        let they = object_ids(s, ctx, o);
                        (they.len() > 1).then(|| {
                            ObjectFilter::in_zone(crate::target::FilterZone::Any)
                                .with(crate::target::Predicate::ObjectIn(they))
                        })
                    }
                    _ => None,
                };
                let host = attached_to
                    .as_ref()
                    .filter(|_| among.is_none())
                    .and_then(|o| object_ids(s, ctx, o).first().copied());
                // Rules 303.4f / 707.6: nor is it chosen for a card that
                // becomes a copy of an Aura as it enters.
                let enchanting = match attached_to {
                    _ if among.is_some() => among.clone(),
                    Some(Objects::Matching(f)) => Some(ctx.capture(s, f)),
                    Some(_) if !is_aura => {
                        let there = crate::target::Predicate::ObjectIn(host.into_iter().collect());
                        Some(ObjectFilter::in_zone(crate::target::FilterZone::Any).with(there))
                    }
                    _ => None,
                };
                // Rule 110.5b: it enters tapped (as replacement effects
                // allow); 122.6a: with the counters it's given.
                if let Some(o) = s.object_mut(id) {
                    o.put_onto_battlefield_tapped = *tapped;
                    o.put_onto_battlefield_with = n.clone();
                    o.put_onto_battlefield_enchanting = enchanting;
                    // Rule 608.2c.
                    o.put_by = Some(put_by(ctx, controller));
                }
                let entered = match host {
                    Some(host) => zones::move_to_battlefield_attached(s, id, controller, host),
                    None if among.is_some() => zones::move_to_battlefield(s, id, controller, false),
                    None if attached_to.is_some() && is_aura => {
                        s.log(msg!("log-nothing-to-enchant-stays", card = s.name_arg(id)));
                        None
                    }
                    None => zones::move_to_battlefield(s, id, controller, false),
                };
                let Some(new) = entered else {
                    // Rule 611.2e: nor is it anything as it enters later.
                    s.entering_with.retain(|(o, _)| *o != id);
                    if let Some(o) = s.object_mut(id) {
                        o.put_by = None;
                        o.put_onto_battlefield_tapped = false;
                        o.put_onto_battlefield_enchanting = None;
                        o.put_onto_battlefield_with.clear();
                        o.put_onto_battlefield_with_if.clear();
                    }
                    continue;
                };
                follow_target(ctx, what, id, new);
                arrived.push(new);
            }
            if together {
                zones::finish_simultaneous_entries(s);
            }
            let groups = simultaneous_timestamps(s, &arrived);
            moved(s, ctx, arrived);
            if let Some(((player, objects), then)) = groups.split_first() {
                return Progress::Pause {
                    player: *player,
                    choice: EffectChoice::OrderTimestamps {
                        objects: objects.clone(),
                        then: then.to_vec(),
                    },
                };
            }
        }
        Effect::PutOntoBattlefieldFaceDown {
            what,
            face_down,
            under,
            tapped,
        } => {
            // Under the controller's control, or (110.2a) the player the
            // effect names.
            let controller = under
                .and_then(|r| players(s, ctx, r).first().copied())
                .unwrap_or(ctx.controller);
            let ids = cards_to_move(s, ctx, what);
            // Rules 701.40e / 701.58e: manifested and cloaked one at a
            // time; otherwise all at once (603.6a).
            let one_by_one = matches!(face_down, FaceDown::Manifest | FaceDown::Cloak);
            let together = ids.len() > 1 && !one_by_one && s.simultaneous_entries.is_none();
            if together {
                s.simultaneous_entries = Some(vec![]);
            }
            let mut arrived = vec![];
            for (i, id) in ids.into_iter().enumerate() {
                if one_by_one && i > 0 {
                    crate::engine::history::new_group(s);
                }
                arrived.extend(crate::mechanics::face_down::put_onto_battlefield(
                    s, id, controller, *face_down, *tapped,
                ));
            }
            if together {
                zones::finish_simultaneous_entries(s);
            }
            // Rule 613.7m: a face-down permanent has no static ability whose
            // timestamp could matter, so their order isn't asked.
            moved(s, ctx, arrived);
        }
        Effect::ManifestDread { player, times } => {
            let Some(p) = per_player(s, ctx, *player, queue, |p| Effect::ManifestDread {
                player: PlayerRef::Specific(p),
                times: times.clone(),
            }) else {
                return Progress::Continue;
            };
            // Rule 608.2h: how many times, computed as it begins.
            let n = amount(s, ctx, times).max(0) as u32;
            if n == 0 {
                moved(s, ctx, vec![]);
                return Progress::Continue;
            }
            queue.push_front(Effect::ManifestingDread {
                player: p,
                remaining: n - 1,
                manifested: vec![],
                began: None,
            });
        }
        Effect::ManifestingDread {
            player,
            remaining,
            manifested,
            began: None,
        } => {
            // Rule 701.62a: look at the top two cards, manifest one (under
            // this player's control, 701.40a), the rest into the graveyard.
            queue.push_front(Effect::ManifestingDread {
                player: *player,
                remaining: *remaining,
                manifested: manifested.clone(),
                began: Some(s.history.this_turn.len()),
            });
            queue.push_front(Effect::ChooseCards {
                chooser: PlayerRef::Specific(*player),
                from: crate::effect::CardSource::TopOfLibrary(2),
                filter: crate::target::ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::BattlefieldFaceDown(
                    crate::mechanics::face_down::FaceDown::Manifest,
                ),
                rest: RestDestination::Graveyard,
                together: vec![],
            });
        }
        Effect::ManifestingDread {
            player,
            remaining,
            manifested,
            began: Some(began),
        } => {
            let p = *player;
            // What this one did: the permanent it manifested and the cards
            // its owner put into their graveyard from their library.
            let now: Option<ObjectId> = ctx
                .last_moved
                .iter()
                .copied()
                .find(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()));
            let milled: Vec<ObjectId> = s
                .history
                .this_turn
                .since(*began)
                .iter()
                .filter_map(|e| match e {
                    crate::event::GameEvent::ZoneChange {
                        object,
                        from: Zone::Library(from),
                        to: Zone::Graveyard(to),
                        ..
                    } if *from == p && *to == p => Some(*object),
                    _ => None,
                })
                .collect();
            let mut all = manifested.clone();
            all.extend(now);
            // Rule 701.62b: the process is complete, even if some or all of
            // it was impossible.
            triggers::fire(
                s,
                crate::event::GameEvent::ManifestedDread {
                    player: p,
                    manifested: now,
                    milled,
                },
            );
            if *remaining > 0 {
                queue.push_front(Effect::ManifestingDread {
                    player: p,
                    remaining: remaining - 1,
                    manifested: all,
                    began: None,
                });
            } else {
                // "Each of those creatures": every one manifested this way.
                moved(s, ctx, all);
            }
        }
        Effect::PutOntoBattlefieldTransformed(what)
        | Effect::PutOntoBattlefieldTransformedUnder { what, .. } => {
            // Rule 712.11a: under the effect's controller's control ("under
            // your control"), or the player it names, back face up.
            let controller = match effect {
                Effect::PutOntoBattlefieldTransformedUnder { under, .. } => {
                    players(s, ctx, *under).first().copied()
                }
                _ => Some(ctx.controller),
            };
            let Some(controller) = controller else {
                return Progress::Continue;
            };
            // Rule 122.6a: "with [N] [kind] counters on it", the number
            // computed before anything moves (608.2h), as `PutOntoBattlefield`.
            let counters: Vec<_> = match effect {
                Effect::PutOntoBattlefieldTransformedUnder {
                    counters: Some((kind, count)),
                    ..
                } => vec![(kind.clone(), amount(s, ctx, count).max(0) as u32)],
                _ => vec![],
            };
            // Rule 110.5b: "tapped and transformed".
            let tapped = matches!(
                effect,
                Effect::PutOntoBattlefieldTransformedUnder { tapped: true, .. }
            );
            let mut arrived = vec![];
            // Rule 303.4f: what it enters attached to, found before anything
            // moves (608.2h).
            let attach = match effect {
                Effect::PutOntoBattlefieldTransformedUnder {
                    attached_to: Some(EntersAttachedTo::Object(o)),
                    ..
                } => match object_ids(s, ctx, o).first() {
                    Some(id) => Some(Target::Object(*id)),
                    None => return Progress::Continue,
                },
                Effect::PutOntoBattlefieldTransformedUnder {
                    attached_to: Some(EntersAttachedTo::Player(p)),
                    ..
                } => match players(s, ctx, *p).first() {
                    Some(p) => Some(Target::Player(*p)),
                    None => return Progress::Continue,
                },
                _ => None,
            };
            for id in cards_to_move(s, ctx, what) {
                if !s.object(id).is_some_and(|o| {
                    matches!(
                        o.zone,
                        Zone::Graveyard(_) | Zone::Exile | Zone::Hand(_) | Zone::Library(_)
                    )
                }) {
                    continue;
                }
                // Rule 608.2c.
                if let Some(o) = s.object_mut(id) {
                    o.put_by = Some(put_by(ctx, controller));
                }
                let Some(new) = double_faced::put_onto_battlefield_transformed(
                    s,
                    id,
                    controller,
                    tapped,
                    counters.clone(),
                    attach,
                ) else {
                    if let Some(o) = s.object_mut(id) {
                        o.put_by = None;
                        // Rule 712.11a: it stays where it is, not crafted.
                        o.crafted_with.clear();
                    }
                    continue;
                };
                arrived.push(new);
            }
            moved(s, ctx, arrived);
        }
        // Rule 702.167c: the crafted permanent remembers the cards exiled to
        // craft it, those still in exile.
        Effect::UsedToCraft { materials, crafted } => {
            let cards: Vec<ObjectId> = object_ids(s, ctx, materials)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Exile))
                .collect();
            for id in object_ids(s, ctx, crafted) {
                if let Some(o) = s.object_mut(id) {
                    o.crafted_with = cards.clone();
                }
            }
        }
        // Rule 607.2a: those still in exile, linked to that object.
        Effect::ExiledWith { cards, with } => {
            let cards: Vec<ObjectId> = object_ids(s, ctx, cards)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Exile))
                .collect();
            if let Some(with) = object_ids(s, ctx, with).first().copied()
                && let Some(o) = s.object_mut(with)
            {
                o.exiled_with.extend(cards);
            }
        }
        Effect::PutOntoBattlefieldFlipped(what) => {
            let mut arrived = vec![];
            for id in cards_to_move(s, ctx, what) {
                // Only a card in another zone (400.7: one that's back on
                // the battlefield is a new object).
                if s.object(id)
                    .is_none_or(|o| matches!(o.zone, Zone::Battlefield | Zone::Stack))
                {
                    continue;
                }
                arrived.extend(crate::mechanics::flip::put_onto_battlefield_flipped(
                    s,
                    id,
                    ctx.controller,
                ));
            }
            moved(s, ctx, arrived);
        }
        // Rules 303.4f / 702.5d: under the effect's controller's control,
        // enchanting that player.
        Effect::PutOntoBattlefieldAttachedToPlayer { what, player } => {
            let Some(p) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            let mut arrived = vec![];
            for id in cards_to_move(s, ctx, what) {
                if !s.object(id).is_some_and(|o| {
                    matches!(
                        o.zone,
                        Zone::Graveyard(_) | Zone::Exile | Zone::Hand(_) | Zone::Library(_)
                    )
                }) {
                    continue;
                }
                if let Some(new) =
                    zones::move_to_battlefield_attached_to_player(s, id, ctx.controller, p)
                {
                    follow_target(ctx, what, id, new);
                    arrived.push(new);
                }
            }
            moved(s, ctx, arrived);
        }
        // Rules 702.65a-b: exchange this Aura with an Aura card in hand,
        // both halves or nothing.
        Effect::AuraSwap { with } => {
            let host = s
                .object(ctx.source)
                .filter(|o| o.is_on_battlefield())
                .and_then(|o| o.attached_to);
            let card = object_ids(s, ctx, with).into_iter().next();
            if let (Some(host), Some(card)) = (host, card) {
                let in_hand = s
                    .object(card)
                    .is_some_and(|o| o.zone == Zone::Hand(o.owner) && o.owner == ctx.controller);
                if in_hand
                    && targets::can_enchant(s, card, host, ctx.controller)
                    && !targets::protected_from(s, host, Some(card))
                {
                    zones::move_to_battlefield_attached(s, card, ctx.controller, host);
                    if let Some(owner) = s.object(ctx.source).map(|o| o.owner) {
                        zones::move_object(s, ctx.source, Zone::Hand(owner));
                    }
                }
            }
        }
        // Rules 614.1c / 614.12: kept on the card until it enters, then
        // judged on the permanent (`zones::apply_enters_replacements`).
        Effect::EntersWithCounters {
            what,
            filter,
            counter,
            count,
        } => {
            let n = amount(s, ctx, count).max(0) as u32;
            let filter = ctx.capture(s, filter);
            for id in object_ids(s, ctx, what) {
                if n > 0
                    && let Some(o) = s.object_mut(id)
                {
                    o.put_onto_battlefield_with_if
                        .push((filter.clone(), counter.clone(), n));
                }
            }
        }
        // Rules 208.2b / 707.2.
        Effect::EntersWithPowerToughness { power, toughness } => {
            let (p, t) = (amount(s, ctx, power), amount(s, ctx, toughness));
            if let Some(o) = s.object_mut(ctx.source) {
                // Rule 400.7: anywhere else it's the printed card again.
                o.original_card.get_or_insert_with(|| o.card.clone());
                let card = std::sync::Arc::make_mut(&mut o.card);
                card.power = Some(p);
                card.toughness = Some(t);
            }
        }
        Effect::EntersWithCountersOf { what, of } => {
            let had: Vec<(crate::object::CounterKind, u32)> = objects_as_known(s, ctx, of)
                .first()
                .and_then(|id| {
                    s.object(*id)
                        .filter(|o| o.is_on_battlefield())
                        .or_else(|| s.last_known.get(id).map(|o| &**o))
                })
                .map(|o| o.counters.iter().map(|(k, n)| (k.clone(), *n)).collect())
                .unwrap_or_default();
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id) {
                    o.put_onto_battlefield_with_if.extend(
                        had.iter()
                            .map(|(k, n)| (ObjectFilter::permanent(), k.clone(), *n)),
                    );
                }
            }
        }
        // Rule 731.3c: each card of a melded or merged permanent.
        Effect::EntersWith { what, changes } => {
            for id in cards_to_move(s, ctx, what) {
                s.entering_with.push((id, changes.clone()));
            }
        }
        Effect::ExileHaunting { what, haunted } => {
            // Rule 702.55b: the card haunts the object the ability
            // targeted.
            let Some(haunted) = object_ids(s, ctx, haunted).first().copied() else {
                return Progress::Continue;
            };
            let mut gone = vec![];
            for id in object_ids(s, ctx, what) {
                s.log(msg!(
                    "log-exiled-haunting",
                    card = s.name_arg(id),
                    creature = s.name_arg(haunted)
                ));
                if let Some(card) = zones::move_object(s, id, Zone::Exile) {
                    if let Some(o) = s.object_mut(card)
                        && o.zone == Zone::Exile
                    {
                        o.haunting = Some(haunted);
                    }
                    gone.push(card);
                }
            }
            moved(s, ctx, gone);
        }
        Effect::Championed(what) => {
            // Rule 702.72c: championed by the source, as the direct result
            // of its champion ability.
            for object in object_ids(s, ctx, what) {
                triggers::fire(
                    s,
                    crate::event::GameEvent::Championed {
                        object,
                        champion: ctx.source,
                        player: ctx.controller,
                    },
                );
            }
        }
        // Rule 701.65a: airbending exiles them (701.65b: an airbend event).
        Effect::Airbend(what) => {
            let objects = object_ids(s, ctx, what);
            let exiled = crate::mechanics::airbend::airbend(s, ctx.controller, objects);
            moved(s, ctx, exiled);
        }
        Effect::ExileRememberingSpell(what) => {
            let spells = object_ids(s, ctx, what);
            let exiled = crate::mechanics::remembered_spell::exile(s, spells);
            moved(s, ctx, exiled);
        }
        // Rules 702.185a-b.
        Effect::WarpExile(what) => {
            let permanents = object_ids(s, ctx, what);
            let exiled = crate::mechanics::warp::exile(s, permanents);
            moved(s, ctx, exiled);
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rule 101.2: those of `ids` this spell or ability can exile
/// (`StaticAbility::CantCauseYouTo`), judged before any of them leaves.
fn exilable(s: &mut GameState, ids: Vec<ObjectId>) -> Vec<ObjectId> {
    let (stay, go): (Vec<_>, Vec<_>) = ids
        .into_iter()
        .partition(|id| s.cant_be_exiled_by_this(*id));
    for id in stay {
        s.log(msg!("log-cant-be-exiled", card = s.name_arg(id)));
    }
    go
}

/// Rule 608.2c: who puts a permanent onto the battlefield under
/// `controller`'s control: the player performing the instruction (the
/// effect's controller, unless it names another), or, of several players
/// each doing their part, `controller`.
fn put_by(ctx: &ResolutionContext, controller: PlayerId) -> PlayerId {
    if ctx.performers.contains(&controller) {
        controller
    } else {
        ctx.performer.unwrap_or(ctx.controller)
    }
}

/// Rule 613.7m: permanents put onto the battlefield at the same time get
/// timestamps in APNAP order: the active player's first, then each other
/// player's. Within a player's, the order is that player's choice; it's
/// asked (the returned groups) only where it can matter, when two or more
/// of them have static abilities that apply in the layers.
fn simultaneous_timestamps(
    s: &mut GameState,
    arrived: &[ObjectId],
) -> Vec<(PlayerId, Vec<ObjectId>)> {
    if arrived.len() < 2 {
        return vec![];
    }
    let mut stamps: Vec<u64> = arrived
        .iter()
        .filter_map(|id| s.object(*id).map(|o| o.timestamp))
        .collect();
    stamps.sort_unstable();
    let mut groups = vec![];
    let mut ordered = vec![];
    for p in s.apnap_order() {
        let mine: Vec<ObjectId> = arrived
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.controller == p))
            .collect();
        let layered = mine
            .iter()
            .filter(|id| {
                s.object(**id)
                    .is_some_and(|o| crate::layers::has_layer_static(&o.card))
            })
            .count();
        if layered >= 2 {
            groups.push((p, mine.clone()));
        }
        ordered.extend(mine);
    }
    for (id, t) in ordered.iter().zip(stamps) {
        if let Some(o) = s.object_mut(*id) {
            o.timestamp = t;
        }
    }
    groups
}
