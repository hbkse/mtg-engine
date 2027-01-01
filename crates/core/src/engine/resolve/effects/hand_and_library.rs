//! Hands and libraries: draw, discard, mill, scry, surveil, search, reveal, shuffle, and
//! what's put into a library.

use super::super::context::{
    amount, cards_to_move, first_object, looked_cards, matching, moved, object_ids,
    per_instructed_player, per_player, players,
};
use super::super::{Progress, leave_stack, take_spell_off_stack};
use super::{
    begin_simultaneous, casts_while_searching, chose_at_random, fire_milled, fixed_together,
    is_any_card, mill, modified_counter_count, player_discards, put_card, put_rest,
    queue_follow_ups, reveals_chosen, searched_event, shuffle_library,
};
use crate::ability::{CausedAction, Instead, ProposedEvent, StaticAbility};
use crate::effect::{
    Amount, CardDestination, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use crate::engine::ask::{Shown, ask};
use crate::engine::asker::Asker;
use crate::engine::{targets, triggers, zones};
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::stack::StackSource;
use crate::state::{Decision, EffectChoice, GameState, Outcome, ResolutionContext};
use crate::target::Target;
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
        // Rule 608.2c: the process, then whether to repeat it.
        // Rule 404.2: each named player arranges their graveyard, in turn.
        Effect::ArrangeGraveyard(who) => {
            let mut players = super::super::context::players(s, ctx, *who).into_iter();
            if let Some(p) = players.next() {
                let rest: Vec<PlayerId> = players.collect();
                for q in rest.into_iter().rev() {
                    queue.push_front(Effect::ArrangeGraveyard(PlayerRef::Specific(q)));
                }
                let cards = s.player(p).graveyard.clone();
                if cards.len() > 1 {
                    return Progress::Pause {
                        player: p,
                        choice: EffectChoice::ArrangeGraveyard { cards },
                    };
                }
            }
        }
        // Rule 404.2: no player chooses the order.
        Effect::ReorderGraveyardAtRandom(who) => {
            for p in players(s, ctx, *who) {
                let mut cards = std::mem::take(&mut s.player_mut(p).graveyard);
                s.rng.shuffle(&mut cards);
                s.player_mut(p).graveyard = cards;
                s.log(msg!(
                    "log-arranges-graveyard-at-random",
                    player = s.player_arg(p)
                ));
            }
        }
        Effect::DrawCards { player, count } => {
            let n = amount(s, ctx, count).max(0);
            // Rule 121.2c: several players draw in APNAP order (`players`
            // lists them that way), each finishing before the next.
            // Rule 121.2: one at a time, so a replaced draw (121.6b) is
            // completed before the next. The cards drawn are "it" / "those
            // cards" for what follows; 121.6c / 614.11b: a replaced draw
            // draws none, so nothing more happens to a card for it.
            // How many "cards drawn this way" there are does count the ones
            // the player drew because of an effect in place of the draws.
            let mut drawn = vec![];
            let mut count = 0;
            for p in players(s, ctx, *player) {
                let before = s.cards_drawn_this_turn(p);
                drawn.extend(zones::draw_cards(s, p, n as u32, &ctx.applied_replacements));
                count += s.cards_drawn_this_turn(p).saturating_sub(before);
            }
            moved(s, ctx, drawn);
            ctx.last_count = Some(count as i32);
        }
        Effect::DrawAndReveal { player } => {
            let mut drawn = vec![];
            for p in players(s, ctx, *player) {
                drawn.extend(zones::draw_and_reveal(s, p, &ctx.applied_replacements));
            }
            moved(s, ctx, drawn);
        }
        Effect::Discard { player, count } => {
            // Rule 101.4: each player chooses in APNAP order, then the cards
            // are all discarded at once.
            begin_simultaneous(s, ctx, *player, crate::state::SimultaneousAction::Discard);
            let Some(p) = per_instructed_player(s, ctx, *player, queue, |p| Effect::Discard {
                player: PlayerRef::Specific(p),
                count: count.clone(),
            }) else {
                return Progress::Continue;
            };
            let hand = s.player(p).hand.clone();
            let count = count
                .as_ref()
                .map(|n| amount(s, ctx, n).max(0) as usize)
                .unwrap_or(hand.len());
            // Rule 101.2: "your opponents can't cause you to discard".
            if count == 0 || s.cant_cause(p, ctx.controller, CausedAction::Discard, None) {
                player_discards(s, ctx, p, vec![], vec![]);
                return Progress::Continue;
            }
            if hand.len() <= count {
                // "The discarded cards" (400.7j) for what follows.
                return discard_named(s, ctx, p, hand);
            } else {
                // Rule 701.9b: the discarding player chooses.
                return Progress::Pause {
                    player: p,
                    choice: EffectChoice::Discard {
                        count,
                        optional: false,
                        up_to: false,
                        then: None,
                        otherwise: None,
                    },
                };
            }
        }
        Effect::DiscardAnyNumber { player, max } => {
            begin_simultaneous(s, ctx, *player, crate::state::SimultaneousAction::Discard);
            let Some(p) =
                per_instructed_player(s, ctx, *player, queue, |p| Effect::DiscardAnyNumber {
                    player: PlayerRef::Specific(p),
                    max: max.clone(),
                })
            else {
                return Progress::Continue;
            };
            let hand = s.player(p).hand.len();
            // Rule 701.9b: "up to N", N computed now (608.2h).
            let most = max
                .as_ref()
                .map_or(hand, |m| (amount(s, ctx, m).max(0) as usize).min(hand));
            if most == 0 {
                player_discards(s, ctx, p, vec![], vec![]);
                return Progress::Continue;
            }
            // Rule 701.9b: the player chooses any number of their cards.
            return Progress::Pause {
                player: p,
                choice: EffectChoice::Discard {
                    count: most,
                    optional: true,
                    up_to: true,
                    then: None,
                    otherwise: None,
                },
            };
        }
        Effect::DiscardAtRandom { player, count }
        | Effect::DiscardMatchingAtRandom { player, count, .. } => {
            begin_simultaneous(s, ctx, *player, crate::state::SimultaneousAction::Discard);
            let filter = match effect {
                Effect::DiscardMatchingAtRandom { filter, .. } => Some(filter.clone()),
                _ => None,
            };
            let for_one = |p| {
                let (player, count) = (PlayerRef::Specific(p), count.clone());
                match filter.clone() {
                    Some(filter) => Effect::DiscardMatchingAtRandom {
                        player,
                        filter,
                        count,
                    },
                    None => Effect::DiscardAtRandom { player, count },
                }
            };
            let Some(p) = per_instructed_player(s, ctx, *player, queue, for_one) else {
                return Progress::Continue;
            };
            // Rule 701.9b: a random discard; nobody chooses. Rule 608.2h:
            // how many is computed now.
            let count = amount(s, ctx, count).max(0);
            let mut hand = s.player(p).hand.clone();
            if let Some(f) = &filter {
                let asker = Asker::of(ctx);
                hand.retain(|id| targets::object_matches(s, f, *id, asker));
            }
            let mut picked = vec![];
            for _ in 0..count {
                if hand.is_empty() {
                    break;
                }
                picked.push(hand.remove(s.rng.below(hand.len() as u64) as usize));
            }
            let before = s.history.this_turn.len();
            let progress = discard_named(s, ctx, p, picked);
            // Rule 701.9b: recorded if any card was (one the player may put
            // on top of their library instead is discarded all the same).
            let discarded = s.history.this_turn.since(before);
            if matches!(progress, Progress::Pause { .. })
                || discarded
                    .iter()
                    .any(|e| matches!(e, crate::event::GameEvent::Discarded { .. }))
            {
                chose_at_random(s, p, crate::event::RandomChoice::Discard);
            }
            return progress;
        }
        Effect::DiscardChosen { player, cards } => {
            let hand = &s.player(*player).hand;
            let cards = cards.iter().copied().filter(|c| hand.contains(c)).collect();
            return discard_named(s, ctx, *player, cards);
        }
        Effect::FromOutsideGame {
            filter,
            to,
            or_choose,
            count,
        } => {
            // Rule 400.11c: cards outside the game are looked at only by an
            // effect that can bring them in, by their characteristics.
            let player = ctx.controller;
            // Rule 406.3: "or choose a face-up [card] you own in exile".
            let objects: Vec<ObjectId> = or_choose
                .as_ref()
                .map(|f| matching(s, ctx, f))
                .unwrap_or_default();
            let candidates: Vec<usize> = s
                .outside_to_choose(player)
                .iter()
                .enumerate()
                .filter(|(_, card)| {
                    targets::card_matches(s, filter, card, Asker::of(ctx).as_player(player))
                })
                .map(|(i, _)| i)
                .collect();
            if !candidates.is_empty() || !objects.is_empty() {
                return Progress::Pause {
                    player,
                    choice: EffectChoice::FromOutsideGame {
                        player,
                        candidates,
                        to: *to,
                        objects,
                        remaining: (*count).max(1),
                        wanted: ctx.wanted(s, filter, player),
                    },
                };
            }
        }
        // Rule 701.48a: learning, or what replaces it (614.1a).
        Effect::Learn => {
            let learning = crate::mechanics::learn::learn(s, ctx);
            queue.push_front(learning);
        }
        Effect::RevealFromOutsideGame { count, chooser } => {
            return reveal_from_outside_game(s, ctx, *count, *chooser);
        }
        Effect::SearchLibraryAndOutsideGame { .. } => {
            return search_with_outside_game(s, ctx, effect, queue);
        }
        Effect::Reveal(what) => {
            let ids = object_ids(s, ctx, what);
            for id in &ids {
                // Rule 701.20a: a face-down permanent is shown for what it
                // is (708.12).
                match s.object(*id).filter(|o| o.face_down) {
                    Some(o) => s.log(msg!(
                        "log-revealed-as",
                        what = o.name_arg(),
                        card = Arg::name(o.card.name.clone())
                    )),
                    None => s.log(msg!("log-revealed", card = s.name_arg(*id))),
                }
            }
            crate::visibility::show(s, &ids, None, RevealEnds::Effect);
            // Rule 608.2c: "the cards revealed this way".
            ctx.last_revealed = ids;
        }
        // Rule 701.20e: a look shows the cards to that player only (the
        // log doesn't name them).
        // Rule 406.3: they may keep looking while the cards stay exiled.
        Effect::MayLookWhileExiled { what, player } => {
            let ids = object_ids(s, ctx, what);
            if let Some(p) = players(s, ctx, *player).first().copied() {
                crate::visibility::show(s, &ids, Some(p), RevealEnds::LeavesZone);
            }
        }
        Effect::LookAt { what, player } => {
            let ids = object_ids(s, ctx, what);
            if let Some(p) = players(s, ctx, *player).first().copied() {
                s.log(msg!(
                    "log-looks-at",
                    player = s.player_arg(p),
                    count = ids.len()
                ));
                crate::visibility::show(s, &ids, Some(p), RevealEnds::Effect);
            }
        }
        Effect::PutIntoLibrary { what, position } => {
            // Rule 400.12: an instruction about a whole zone ("shuffle your
            // graveyard into your library") affects the cards there now.
            let mut ids = cards_to_move(s, ctx, what);
            // Rule 405.1: a spell put into a library leaves the stack with
            // its entry (`take_spell_off_stack`, as each card moves).
            // 702.34a: one cast with flashback is exiled instead; 707.10a: a
            // copy ceases to exist, so where it would go isn't chosen.
            ids.retain(|&id| {
                let Some(flashback) = s
                    .stack
                    .iter()
                    .find(|e| e.source == StackSource::Spell(id))
                    .map(|e| e.flashback)
                else {
                    return true;
                };
                if flashback || s.object(id).is_some_and(|o| o.is_copy) {
                    take_spell_off_stack(s, id);
                    leave_stack(s, id, flashback);
                    return false;
                }
                true
            });
            // Rule 401.4: a random order nobody chooses.
            if let LibraryPosition::BottomInRandomOrder = position {
                s.rng.shuffle(&mut ids);
            }
            // Rule 401.4: several cards put together where the text says
            // nobody to order them: each owner arranges theirs, in APNAP
            // order; the cards of the owners after the first follow once
            // the first has ordered theirs.
            if matches!(
                position,
                LibraryPosition::TopArrangedByOwner | LibraryPosition::BottomArrangedByOwner
            ) {
                ids.retain(|id| s.object(*id).is_some());
                let bottom = *position == LibraryPosition::BottomArrangedByOwner;
                let mut groups: Vec<(PlayerId, Vec<ObjectId>)> = s
                    .apnap_order()
                    .into_iter()
                    .map(|p| {
                        let theirs: Vec<ObjectId> = ids
                            .iter()
                            .copied()
                            .filter(|id| s.object(*id).is_some_and(|o| o.owner == p))
                            .collect();
                        (p, theirs)
                    })
                    .filter(|(_, theirs)| !theirs.is_empty())
                    .collect();
                // Owners with a single card have nothing to arrange.
                let (several, single): (Vec<_>, Vec<_>) =
                    groups.drain(..).partition(|(_, theirs)| theirs.len() > 1);
                let single: Vec<ObjectId> = single.into_iter().flat_map(|(_, t)| t).collect();
                let plain = if bottom {
                    LibraryPosition::Bottom
                } else {
                    LibraryPosition::Top
                };
                let mut rest: Vec<(PlayerId, Vec<ObjectId>)> = several;
                if rest.is_empty() {
                    ids = single;
                } else {
                    let (owner, first) = rest.remove(0);
                    for (_, cards) in rest.into_iter().rev() {
                        queue.push_front(Effect::PutIntoLibrary {
                            what: Objects::LastMoved,
                            position: position.clone(),
                        });
                        queue.push_front(Effect::LastMovedAre(cards));
                    }
                    if !single.is_empty() {
                        queue.push_front(Effect::PutIntoLibrary {
                            what: Objects::LastMoved,
                            position: plain,
                        });
                        queue.push_front(Effect::LastMovedAre(single));
                    }
                    return Progress::Pause {
                        player: owner,
                        choice: EffectChoice::OrderCards {
                            cards: first,
                            bottom,
                        },
                    };
                }
            }
            // Rules 401.4 / 608.2d: "in any order": the text has the player
            // putting them there (the controller, or the player the text
            // names) order them, whoever owns them.
            if matches!(
                position,
                LibraryPosition::TopInAnyOrder | LibraryPosition::BottomInAnyOrder
            ) {
                ids.retain(|id| s.object(*id).is_some());
                // Rule 701.20e: "look at the top N cards ..., then put
                // them back in any order": the player ordering library
                // cards looks at them.
                let in_library: Vec<ObjectId> = ids
                    .iter()
                    .copied()
                    .filter(|id| {
                        s.object(*id)
                            .is_some_and(|o| matches!(o.zone, Zone::Library(_)))
                    })
                    .collect();
                let orderer = ctx.chooser.unwrap_or(ctx.controller);
                crate::visibility::show(s, &in_library, Some(orderer), RevealEnds::Effect);
                if ids.len() > 1 {
                    return Progress::Pause {
                        player: orderer,
                        choice: EffectChoice::OrderCards {
                            cards: ids,
                            bottom: *position == LibraryPosition::BottomInAnyOrder,
                        },
                    };
                }
            }
            // Rules 401.4 / 608.2c: "its owner puts it on their choice of the
            // top or bottom of their library" for several objects: each
            // owner chooses for theirs, then they all move at once.
            if *position == LibraryPosition::OwnerChooses {
                ids.retain(|id| s.object(*id).is_some());
                if ids.len() > 1 {
                    let ask = s
                        .apnap_order()
                        .into_iter()
                        .map(|p| {
                            let theirs: Vec<ObjectId> = ids
                                .iter()
                                .copied()
                                .filter(|id| s.object(*id).is_some_and(|o| o.owner == p))
                                .collect();
                            (p, theirs)
                        })
                        .filter(|(_, theirs)| !theirs.is_empty())
                        .collect();
                    queue.push_front(Effect::PutIntoLibrariesAsChosen {
                        ask,
                        top: vec![],
                        bottom: vec![],
                    });
                    return Progress::Continue;
                }
            }
            let mut gone = vec![];
            let mut owners = vec![];
            for id in ids {
                let Some(owner) = s.object(id).map(|o| o.owner) else {
                    continue;
                };
                // The owner's choice takes the spell off the stack once
                // it's made (`answer_option`, `TopOrBottom`).
                if !matches!(
                    position,
                    LibraryPosition::OwnerChooses
                        | LibraryPosition::OwnerChoosesNthFromTopOrBottom(_)
                ) {
                    take_spell_off_stack(s, id);
                }
                match position {
                    LibraryPosition::Top
                    | LibraryPosition::Shuffled
                    | LibraryPosition::TopInAnyOrder
                    | LibraryPosition::TopArrangedByOwner => {
                        gone.extend(zones::move_object(s, id, Zone::Library(owner)));
                    }
                    LibraryPosition::Bottom
                    | LibraryPosition::BottomInRandomOrder
                    | LibraryPosition::BottomInAnyOrder
                    | LibraryPosition::BottomArrangedByOwner => {
                        gone.extend(zones::move_to_library_bottom(s, id));
                    }
                    LibraryPosition::NthFromTop(n) => {
                        gone.extend(zones::move_to_library_nth_from_top(s, id, *n));
                    }
                    // Rule 401.7: N as the card is put there.
                    LibraryPosition::NthFromTopAmount(n) => {
                        let n = amount(s, ctx, n).max(1) as u32;
                        gone.extend(zones::move_to_library_nth_from_top(s, id, n));
                    }
                    LibraryPosition::OwnerChooses => {
                        return Progress::Pause {
                            player: owner,
                            choice: EffectChoice::TopOrBottom {
                                card: id,
                                from_top: None,
                                clash: false,
                            },
                        };
                    }
                    // Rule 401.4: the owner chooses the position.
                    LibraryPosition::OwnerChoosesNthFromTopOrBottom(n) => {
                        return Progress::Pause {
                            player: owner,
                            choice: EffectChoice::TopOrBottom {
                                card: id,
                                from_top: Some(*n),
                                clash: false,
                            },
                        };
                    }
                }
                if !owners.contains(&owner) {
                    owners.push(owner);
                }
            }
            if let LibraryPosition::Shuffled = position {
                // Rules 701.24c-d: the library is shuffled even if none of
                // the objects (or no objects at all) went into it.
                if owners.is_empty() {
                    let fallback = match what {
                        // "Target player shuffles up to three target
                        // cards from their graveyard into their library".
                        Objects::EachTarget => {
                            ctx.chosen_targets().iter().flatten().find_map(|t| match t {
                                Target::Player(p) => Some(*p),
                                _ => None,
                            })
                        }
                        Objects::This => s.last_known_object(ctx.source).map(|o| o.owner),
                        Objects::Target(i) => match ctx.targets.get(*i).copied().flatten() {
                            Some(Target::Object(id)) => s.last_known_object(id).map(|o| o.owner),
                            _ => None,
                        },
                        Objects::Triggering | Objects::TriggeringOther => first_object(ctx, what)
                            .and_then(|id| s.last_known_object(id))
                            .map(|o| o.owner),
                        // "Target player shuffles their graveyard into their
                        // library": the one player whose cards they'd be.
                        Objects::Matching(f) => {
                            use crate::target::{ControllerFilter, Predicate};
                            f.all.iter().find_map(|p| match p {
                                Predicate::Controller(c) | Predicate::Owner(c)
                                    if *c != ControllerFilter::Any =>
                                {
                                    let by = Asker::of(ctx);
                                    let mut theirs = s
                                        .players_in_game()
                                        .filter(|p| targets::player_matches(s, *c, *p, by));
                                    theirs.next().filter(|_| theirs.next().is_none())
                                }
                                _ => None,
                            })
                        }
                        _ => None,
                    };
                    // Inside "each player ...", the library is that
                    // player's ("each player shuffles their hand and
                    // graveyard into their library").
                    owners.push(fallback.or(ctx.that_player).unwrap_or(ctx.controller));
                }
                for owner in owners {
                    shuffle_library(s, owner);
                }
            }
            // Rule 401.4: who knows which of several cards is where.
            let arranged = match position {
                LibraryPosition::BottomInRandomOrder => crate::visibility::Arranged::Randomly,
                _ => crate::visibility::Arranged::ByOwner,
            };
            crate::visibility::placed_together(s, &gone, arranged);
            // Rules 713.8a / 731.3a: a melded or merged permanent put on the
            // top or the bottom of its owner's library is several cards
            // there, which the owner orders (without revealing the order).
            // In between, they're ordered where they are
            // (`move_to_library_nth_from_top`).
            let ordered = match position {
                LibraryPosition::Shuffled
                | LibraryPosition::BottomInRandomOrder
                | LibraryPosition::NthFromTop(_)
                | LibraryPosition::NthFromTopAmount(_) => None,
                LibraryPosition::Bottom
                | LibraryPosition::BottomInAnyOrder
                | LibraryPosition::BottomArrangedByOwner => Some(true),
                _ => Some(false),
            };
            if let Some(bottom) = ordered {
                order_cards_of_one_permanent(s, &gone, bottom);
            }
            moved(s, ctx, gone);
        }
        Effect::PutIntoLibrariesAsChosen { ask, top, bottom } => {
            if let Some(((owner, cards), rest)) = ask.split_first() {
                return Progress::Pause {
                    player: *owner,
                    choice: EffectChoice::LibraryPositions {
                        cards: cards.clone(),
                        top: None,
                        then: Box::new(Effect::PutIntoLibrariesAsChosen {
                            ask: rest.to_vec(),
                            top: top.clone(),
                            bottom: bottom.clone(),
                        }),
                    },
                };
            }
            // Rule 405.1: a spell among them leaves the stack with its entry.
            for id in top.iter().chain(bottom) {
                take_spell_off_stack(s, *id);
            }
            let mut gone = vec![];
            for id in top.iter().rev() {
                if let Some(owner) = s.object(*id).map(|o| o.owner) {
                    gone.extend(zones::move_object(s, *id, Zone::Library(owner)));
                }
            }
            let on_top = gone.clone();
            for id in bottom {
                gone.extend(zones::move_to_library_bottom(s, *id));
            }
            // Rule 401.4: each owner arranged theirs, on top and on the
            // bottom.
            let arranged = crate::visibility::Arranged::ByOwner;
            crate::visibility::placed_together(s, &on_top, arranged);
            crate::visibility::placed_together(s, &gone[on_top.len()..], arranged);
            moved(s, ctx, gone);
        }
        // Rules 701.22 and 701.25: scrying or surveilling with no cards to
        // look at asks nothing. Rules 701.22b / 701.25c: scry 0 and surveil 0
        // are no event; otherwise 701.22d / 701.25d: "whenever you scry"
        // triggers even when the library was empty.
        // Rule 701.22c: "each player scries" (`ForEachPlayer`): each in
        // APNAP order, the cards staying where they are until they move.
        Effect::Scry(n) => {
            let who = ctx.that_player.unwrap_or(ctx.controller);
            // How many, or what happens instead: the effect, for its
            // controller, from its source.
            type Scrying = (u32, Option<(Effect, PlayerId, ObjectId)>);
            let mut scrying: Scrying = (amount(s, ctx, n).max(0) as u32, None);
            // Rule 614.1a: "scry that many cards plus one instead", "draw
            // that many cards instead".
            crate::engine::replacement::apply_all(
                s,
                &mut scrying,
                who,
                crate::target::Target::Player(who),
                |s, (count, _)| {
                    msg!(
                        "replacement-event-scry",
                        player = s.player_arg(who),
                        count = *count
                    )
                },
                |s, (count, replaced)| {
                    // Rule 701.22b: scrying 0 is no event.
                    if *count == 0 || replaced.is_some() {
                        return vec![];
                    }
                    crate::engine::replacement::static_replacements(s, None, |e| {
                        matches!(e, ProposedEvent::Scry { .. })
                    })
                    .into_iter()
                    .filter_map(|(src, index, st)| match st {
                        StaticAbility::Replace {
                            event: ProposedEvent::Scry { who: p },
                            instead:
                                instead @ (Instead::Double | Instead::Plus(_) | Instead::Effect(_)),
                        } if GameState::who_ok(p, who, src.controller) => {
                            let instead = instead.evaluated(s, src.controller, src.id);
                            Some(crate::engine::replacement::Applicable::of_static(
                                src,
                                index,
                                (instead, src.controller, src.id),
                            ))
                        }
                        _ => None,
                    })
                    .collect()
                },
                |_, (count, replaced), (instead, controller, source)| match instead {
                    Instead::Effect(effect) => *replaced = Some((*effect, controller, source)),
                    instead => *count = modified_counter_count(*count, &instead),
                },
            );
            let (n, replaced) = scrying;
            if let Some((effect, controller, source)) = replaced {
                s.log(msg!(
                    "log-scry-replaced",
                    player = s.player_arg(who),
                    count = n
                ));
                // "That player" is the one who would have scried, "that
                // many" how many cards.
                let mut ctx = ResolutionContext::new(controller, source);
                ctx.that_player = Some(who);
                ctx.event_amount = n as i32;
                super::super::execute_replacement(s, &effect, &ctx);
                return Progress::Continue;
            }
            let looked: Vec<ObjectId> = s
                .player(who)
                .library
                .iter()
                .take(n as usize)
                .copied()
                .collect();
            if !looked.is_empty() {
                // Rules 701.22a / 701.20e: the scrying player looks at them.
                crate::visibility::show(s, &looked, Some(who), RevealEnds::Effect);
                return Progress::Pause {
                    player: who,
                    choice: EffectChoice::Scry { looked },
                };
            }
            if n > 0 {
                triggers::fire(
                    s,
                    crate::event::GameEvent::Scried {
                        player: who,
                        looked: 0,
                    },
                );
            }
        }
        // Rule 701.29a: fateseal N: the controller looks at the top N of
        // another player's library and chooses which go to its bottom.
        Effect::Fateseal { amount: n, library } => {
            let n = amount(s, ctx, n).max(0) as usize;
            let chooser = ctx.controller;
            // One library at a time; a later one waits its turn.
            let mut owners = players(s, ctx, *library).into_iter();
            let Some(owner) = owners.next() else {
                return Progress::Continue;
            };
            for later in owners.rev() {
                queue.push_front(Effect::Fateseal {
                    amount: Amount::Fixed(n as i32),
                    library: PlayerRef::Specific(later),
                });
            }
            let looked: Vec<ObjectId> = s.player(owner).library.iter().take(n).copied().collect();
            if !looked.is_empty() {
                // Rule 701.29a: the fatesealing player looks at them.
                crate::visibility::show(s, &looked, Some(chooser), RevealEnds::Effect);
                return Progress::Pause {
                    player: chooser,
                    choice: EffectChoice::Fateseal { looked },
                };
            }
        }
        Effect::Surveil(n) => {
            let who = ctx.that_player.unwrap_or(ctx.controller);
            let n = amount(s, ctx, n).max(0) as u32;
            moved(s, ctx, vec![]);
            // Rule 701.25a: "you may look at an additional N cards each
            // time you surveil" (`StaticAbility::SurveilLooksAtAdditional`).
            let additional: u32 = if n > 0 {
                let more = |st: &StaticAbility| {
                    matches!(st, StaticAbility::SurveilLooksAtAdditional { .. })
                };
                s.player_statics(who, more)
                    .iter()
                    .map(|st| match st {
                        StaticAbility::SurveilLooksAtAdditional { count } => *count,
                        _ => 0,
                    })
                    .sum()
            } else {
                0
            };
            let looked: Vec<ObjectId> = s
                .player(who)
                .library
                .iter()
                .take((n + additional) as usize)
                .copied()
                .collect();
            if !looked.is_empty() {
                // Rules 701.25a / 701.20e: the surveilling player looks at
                // them.
                crate::visibility::show(s, &looked, Some(who), RevealEnds::Effect);
                return Progress::Pause {
                    player: who,
                    choice: EffectChoice::Surveil { looked },
                };
            }
            // Nothing was put into the graveyard this way.
            moved(s, ctx, vec![]);
            if n > 0 {
                triggers::fire(s, crate::event::GameEvent::Surveilled { player: who });
            }
        }
        Effect::Mill { player, count } => {
            let count = amount(s, ctx, count).max(0) as u32;
            let mut milled = vec![];
            for p in players(s, ctx, *player) {
                milled.extend(mill(s, p, count).into_iter().map(|card| (p, card)));
            }
            let milled = fire_milled(s, milled);
            moved(s, ctx, milled);
        }
        Effect::Search {
            shuffle,
            filter,
            max,
            together,
            destination,
        } => {
            // Rule 701.23a: the searching player looks at their whole
            // library; rule 608.2h: "up to N" is computed now.
            let chooser = ctx.that_player.unwrap_or(ctx.controller);
            let max = amount(s, ctx, max);
            // Rule 107.1c.
            let any_number = max == i32::MAX;
            let max = max.max(0) as usize;
            // Rule 701.24a: "then shuffle", unless the card shuffles once
            // after several searches.
            let rest = if *shuffle {
                RestDestination::ShuffleLibrary
            } else {
                RestDestination::Stay
            };
            // Rules 701.23 / 101.2: a player who can't search their
            // library ("players can't search libraries", an opponent's
            // "can't cause their controller to search their library"): no
            // search, though the library is still shuffled.
            if s.cant_search(chooser, chooser, ctx.controller) {
                if *destination == CardDestination::Stay {
                    ctx.last_chosen.clear();
                }
                moved(s, ctx, vec![]);
                if *shuffle {
                    shuffle_library(s, chooser);
                }
                return Progress::Continue;
            }
            let looked = looked_cards(s, ctx, chooser, &crate::effect::CardSource::Library);
            s.searching = Some(chooser);
            crate::visibility::show(s, &looked, Some(chooser), RevealEnds::Effect);
            if casts_while_searching(s, ctx, chooser, &looked, effect, queue) {
                return Progress::Continue;
            }
            searched_event(s, chooser, chooser);
            let candidates: Vec<ObjectId> = looked
                .iter()
                .copied()
                .filter(|id| {
                    targets::object_matches(s, filter, *id, Asker::of(ctx).as_player(chooser))
                })
                .collect();
            if candidates.is_empty() || max == 0 {
                s.searching = None;
                if *destination == CardDestination::Stay {
                    // Nothing found.
                    ctx.last_chosen.clear();
                }
                // Rule 608.2c: "that card" is none, not one an earlier
                // instruction moved; "that many" is 0.
                moved(s, ctx, vec![]);
                // Rule 701.24a: "then shuffle" happens all the same.
                let _ = put_rest(s, chooser, looked, rest);
                return Progress::Continue;
            }
            // Rule 701.23d: a search simply for a number of cards ("two
            // cards", no stated quality) must find that many, or as many as
            // there are; 701.23b: one for cards with a stated quality may
            // find fewer.
            let any_card = is_any_card(filter, together);
            // Rule 608.2c: "those permanents" are the ones named by now.
            let together = &fixed_together(s, ctx, together);
            let min = if any_card {
                max.min(candidates.len())
            } else {
                0
            };
            return Progress::Pause {
                player: chooser,
                choice: EffectChoice::ChooseCards {
                    min,
                    max,
                    candidates,
                    looked,
                    destination: *destination,
                    rest,
                    together: together.clone(),
                    shuffles: None,
                    reveals: reveals_chosen(destination, filter, together),
                    wanted: ctx.wanted_number(s, filter, chooser, any_number),
                },
            };
        }
        Effect::RevealUntil {
            player,
            filter,
            destination,
            rest,
            count,
            choose,
        } => {
            let Some(p) = per_player(s, ctx, *player, queue, |p| Effect::RevealUntil {
                player: PlayerRef::Specific(p),
                filter: filter.clone(),
                destination: *destination,
                rest: *rest,
                count: count.clone(),
                choose: choose.clone(),
            }) else {
                return Progress::Continue;
            };
            // Rule 701.20a: reveal from the top until enough match (608.2h:
            // how many computed now).
            let wanted = count
                .as_ref()
                .map_or(1, |n| amount(s, ctx, n).max(0) as usize);
            // Rule 608.2h: what the card must be ("with lesser mana value
            // [than the sacrificed creature]") is fixed as this resolves.
            let library = s.player(p).library.clone();
            let mut revealed = vec![];
            let mut found = vec![];
            for id in library {
                if found.len() >= wanted {
                    break;
                }
                if targets::object_matches(s, filter, id, Asker::of(ctx).as_player(p)) {
                    found.push(id);
                } else {
                    revealed.push(id);
                }
            }
            // Rule 701.20a: every card turned over is revealed.
            crate::visibility::show(s, &revealed, None, RevealEnds::Effect);
            crate::visibility::show(s, &found, None, RevealEnds::Effect);
            // Rule 608.2d: "put any number of those cards ...": chosen now.
            if let Some(choice) = choose {
                let looked: Vec<ObjectId> = s
                    .player(p)
                    .library
                    .iter()
                    .copied()
                    .filter(|id| found.contains(id) || revealed.contains(id))
                    .collect();
                let candidates: Vec<ObjectId> = looked
                    .iter()
                    .copied()
                    .filter(|id| {
                        targets::object_matches(s, &choice.filter, *id, Asker::of(ctx).as_player(p))
                    })
                    .collect();
                if candidates.is_empty() {
                    moved(s, ctx, vec![]);
                    let follow = put_rest(s, p, looked, *rest);
                    queue_follow_ups(queue, follow, vec![]);
                    return Progress::Continue;
                }
                return Progress::Pause {
                    player: ctx.controller,
                    choice: EffectChoice::ChooseCards {
                        min: 0,
                        max: candidates.len(),
                        candidates,
                        looked,
                        destination: *destination,
                        rest: *rest,
                        together: fixed_together(s, ctx, &choice.together),
                        shuffles: None,
                        reveals: false,
                        wanted: ctx.wanted_number(s, &choice.filter, p, true),
                    },
                };
            }
            // Rule 608.2c: with the revealed cards staying where they are,
            // "all revealed cards" for later instructions ("put all revealed
            // cards not cast this way on the bottom"): those still there.
            if *rest == RestDestination::Stay {
                let left = s
                    .player(p)
                    .library
                    .iter()
                    .copied()
                    .filter(|id| found.contains(id) || revealed.contains(id))
                    .collect();
                ctx.call(Name::ALL_REVEALED, Outcome::of(left));
            }
            // Rule 608.2c: "that card" is where it went.
            let mut arrived = vec![];
            // Rules 603.6a / 614.12: those put onto the battlefield enter at
            // the same time, each seeing the others enter. (A destination in
            // another zone enters nothing: the batch stays empty.)
            let together = found.len() > 1 && s.simultaneous_entries.is_none();
            if together {
                s.simultaneous_entries = Some(vec![]);
            }
            for id in found {
                arrived.extend(put_card(s, p, id, destination, ctx.source, ctx.controller));
            }
            if together {
                zones::finish_simultaneous_entries(s);
            }
            if *destination == CardDestination::Stay {
                ctx.last_chosen = arrived.clone();
            }
            moved(s, ctx, arrived.clone());
            let follow = put_rest(s, p, revealed, *rest);
            queue_follow_ups(queue, follow, arrived);
        }
        Effect::Shuffle { player } => {
            for p in players(s, ctx, *player) {
                shuffle_library(s, p);
            }
        }
        Effect::ExchangeZones { player, a, b } => {
            // Rules 701.12d / 701.12f: the cards trade zones, all at once
            // (each zone's cards as they were before), even if one of the
            // zones is empty.
            for p in players(s, ctx, *player) {
                use crate::target::FilterZone;
                let zone = |z: &FilterZone| match z {
                    FilterZone::Hand => Some(Zone::Hand(p)),
                    FilterZone::Library => Some(Zone::Library(p)),
                    FilterZone::Graveyard => Some(Zone::Graveyard(p)),
                    _ => None,
                };
                let (Some(za), Some(zb)) = (zone(a), zone(b)) else {
                    continue;
                };
                let cards_in = |s: &GameState, z: Zone| match z {
                    Zone::Hand(_) => s.player(p).hand.clone(),
                    Zone::Library(_) => s.player(p).library.clone(),
                    _ => s.player(p).graveyard.clone(),
                };
                let from_a = cards_in(s, za);
                let from_b = cards_in(s, zb);
                for id in from_a {
                    zones::move_object(s, id, zb);
                }
                for id in from_b {
                    zones::move_object(s, id, za);
                }
            }
        }
        // Rule 701.9a: each owner discards those in their hand.
        // Rules 101.4 / 701.21a: with the permanents among them sacrificed at
        // the same time (`Effect::SacrificeOrDiscard`).
        Effect::DiscardObjects(what) | Effect::SacrificeOrDiscard(what) => {
            let mut by_owner: Vec<(PlayerId, Vec<ObjectId>)> = vec![];
            let ids = object_ids(s, ctx, what);
            let sacrificed: Vec<(PlayerId, ObjectId)> = ids
                .iter()
                .filter(|_| matches!(effect, Effect::SacrificeOrDiscard(_)))
                .filter_map(|id| s.object(*id))
                .filter(|o| o.is_on_battlefield())
                .map(|o| (o.controller, o.id))
                .collect();
            for id in ids {
                if let Some(owner) = s.object(id).map(|o| o.owner)
                    && s.player(owner).hand.contains(&id)
                {
                    match by_owner.iter_mut().find(|(p, _)| *p == owner) {
                        Some((_, cards)) => cards.push(id),
                        None => by_owner.push((owner, vec![id])),
                    }
                }
            }
            // Rule 101.4: several players' cards are all discarded at once.
            let batch = by_owner.len() > 1 || !sacrificed.is_empty();
            if by_owner.is_empty() && batch {
                by_owner.push((ctx.controller, vec![]));
            }
            ctx.simultaneous = batch.then(|| crate::state::SimultaneousBatch {
                action: crate::state::SimultaneousAction::Discard,
                players_left: by_owner.len() as u32,
                chosen: sacrificed,
                to_library: vec![],
            });
            for (player, cards) in by_owner.into_iter().rev() {
                queue.push_front(Effect::DiscardChosen { player, cards });
            }
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rule 701.9a: `player` discards `cards`, named by an effect rather than
/// chosen by them. Rule 614.1a: when an effect lets them put cards
/// discarded by an effect on top of their library instead ("discard it, but
/// you may put it on top of your library instead of into your graveyard"),
/// they choose which first.
fn discard_named(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    player: PlayerId,
    cards: Vec<ObjectId>,
) -> Progress {
    if !cards.is_empty()
        && super::super::choices::may_put_discards_on_library(s, player, &cards, ctx.controller)
    {
        return Progress::Pause {
            player,
            choice: EffectChoice::DiscardToLibrary {
                discarded: cards,
                then: None,
                otherwise: None,
            },
        };
    }
    player_discards(s, ctx, player, cards, vec![]);
    Progress::Continue
}

/// Rules 400.11b-c: "you may reveal exactly N cards you own with different
/// names from outside the game": only if there are N names to reveal.
#[inline(never)]
fn reveal_from_outside_game(
    s: &mut GameState,
    ctx: &ResolutionContext,
    count: u32,
    chooser: PlayerRef,
) -> Progress {
    let player = ctx.controller;
    let sideboard = s.outside_to_choose(player);
    let mut names: Vec<&str> = sideboard
        .iter()
        .filter(|c| c.has_name(&c.name))
        .map(|c| c.name.as_str())
        .collect();
    names.sort_unstable();
    names.dedup();
    let chooser = players(s, ctx, chooser).first().copied();
    if let Some(chooser) = chooser
        && count > 0
        && names.len() >= count as usize
    {
        let candidates = super::super::choices::reveal_candidates(sideboard, &[]);
        return Progress::Pause {
            player,
            choice: EffectChoice::RevealFromOutsideGame {
                player,
                candidates,
                revealed: vec![],
                count: count as usize,
                chooser,
            },
        };
    }
    Progress::Continue
}

/// Rules 701.23a / 400.11b: "search your library and/or outside the game
/// for exactly N [filter] cards [with different names]": the searched
/// library is an event (701.23a) and is shuffled even if nothing is found
/// (701.24a); the controller finds the cards one at a time, and may find
/// none (701.23b), but only if N can be found at all. A search that leaves
/// the library out neither searches nor shuffles it; one that includes the
/// graveyard may find its cards too.
fn search_with_outside_game(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    effect: &Effect,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    let Effect::SearchLibraryAndOutsideGame {
        filter,
        count,
        different_names,
        chooser,
        to_hand,
        library: search_library,
        graveyard: search_graveyard,
    } = effect
    else {
        return Progress::Continue;
    };
    let (count, different_names, to_hand) = (*count as usize, *different_names, *to_hand as usize);
    let player = ctx.controller;
    // Rules 701.23 / 101.2: a library the player can't search isn't
    // searched (nor shuffled: "if you search your library this way").
    let search_library = &(*search_library && !s.cant_search(player, player, player));
    let looked = if *search_library {
        let looked = looked_cards(s, ctx, player, &crate::effect::CardSource::Library);
        // Rule 701.23a: the searching player looks at their library.
        s.searching = Some(player);
        crate::visibility::show(s, &looked, Some(player), RevealEnds::Effect);
        if casts_while_searching(s, ctx, player, &looked, effect, queue) {
            return Progress::Continue;
        }
        searched_event(s, player, player);
        looked
    } else {
        vec![]
    };
    let library: Vec<ObjectId> = looked
        .into_iter()
        .filter(|id| targets::object_matches(s, filter, *id, Asker::of(ctx).as_player(player)))
        .collect();
    let graveyard: Vec<ObjectId> = if *search_graveyard {
        s.player(player)
            .graveyard
            .iter()
            .copied()
            .filter(|id| targets::object_matches(s, filter, *id, Asker::of(ctx).as_player(player)))
            .collect()
    } else {
        vec![]
    };
    let outside: Vec<usize> = (0..s.outside_to_choose(player).len())
        .filter(|i| {
            targets::card_matches(
                s,
                filter,
                &s.player(player).sideboard[*i],
                Asker::of(ctx).as_player(player),
            )
        })
        .collect();
    // Rule 201.2c: enough different names (or cards) to find exactly N.
    let available = if different_names {
        let mut names: Vec<String> = library
            .iter()
            .chain(&graveyard)
            .filter_map(|id| s.object(*id).map(|o| o.card.name.clone()))
            .chain(
                outside
                    .iter()
                    .map(|i| s.player(player).sideboard[*i].name.clone()),
            )
            .collect();
        names.sort_unstable();
        names.dedup();
        names.len()
    } else {
        library.len() + outside.len() + graveyard.len()
    };
    let chooser = players(s, ctx, *chooser).first().copied();
    match chooser {
        Some(chooser) if count > 0 && available >= count => Progress::Pause {
            player,
            choice: EffectChoice::SearchWithOutsideGame {
                player,
                library,
                outside,
                graveyard,
                shuffle: *search_library,
                found: vec![],
                count,
                different_names,
                chooser,
                to_hand,
                wanted: ctx.wanted(s, filter, player),
            },
        },
        _ => {
            s.searching = None;
            if *search_library {
                shuffle_library(s, player);
            }
            Progress::Continue
        }
    }
}

/// Rules 713.8a / 731.3a: `moved` are now on the top or the bottom of their
/// owners' libraries, and each melded or merged permanent among them is
/// several cards there: each owner orders theirs.
fn order_cards_of_one_permanent(s: &mut GameState, moved: &[ObjectId], bottom: bool) {
    let mut by_owner: Vec<(PlayerId, Vec<ObjectId>)> = vec![];
    for id in moved {
        // Rule 111.1: a token isn't a card.
        let cards: Vec<ObjectId> = crate::mechanics::meld::with_other_melded_cards(s, vec![*id])
            .into_iter()
            .filter(|c| s.object(*c).is_some_and(|o| !o.card.is_token))
            .collect();
        let Some(owner) = s.object(*id).map(|o| o.owner).filter(|_| cards.len() > 1) else {
            continue;
        };
        match by_owner.iter_mut().find(|(p, _)| *p == owner) {
            Some((_, theirs)) => theirs.extend(cards),
            None => by_owner.push((owner, cards)),
        }
    }
    // Rule 101.4: the active player chooses first.
    let active = s.turn.active_player;
    by_owner.sort_by_key(|(owner, _)| *owner != active);
    for (player, cards) in by_owner {
        let question = Decision::EffectChoice {
            player,
            choice: EffectChoice::OrderCards {
                cards: cards.clone(),
                bottom,
            },
        };
        let Some(order) = ask(s, question, Shown::Now, |_, answer| {
            crate::engine::ask::in_order(&cards, answer)
        }) else {
            return;
        };
        let library = &mut s.player_mut(player).library;
        let mut places: Vec<usize> = library
            .iter()
            .enumerate()
            .filter(|(_, c)| cards.contains(c))
            .map(|(i, _)| i)
            .collect();
        places.sort_unstable();
        for (place, card) in places.into_iter().zip(order) {
            library[place] = card;
        }
    }
}
