//! Keyword actions and what a keyword does to a permanent or a player.

use super::super::Progress;
use super::super::context::{
    amount, first_object, object_ids, objects_as_known, per_player, players,
};
use super::{blight, put_counters, still_what_it_was};
use crate::effect::{Amount, Effect, Objects, PlayerRef};
use crate::engine::ask::{Shown, ask};
use crate::engine::{triggers, zones};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::{Decision, EffectChoice, GameState, ResolutionContext};
use crate::target::ObjectFilter;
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
        Effect::Endure { what, n } => {
            // Rule 701.63b: endure 0 does nothing.
            let n = amount(s, ctx, n);
            if n <= 0 {
                return Progress::Continue;
            }
            let Some(id) =
                first_object(ctx, what).or_else(|| object_ids(s, ctx, what).first().copied())
            else {
                return Progress::Continue;
            };
            // Rules 701.63a / 113.7a: its controller, as it last existed if
            // it has left the battlefield.
            let on_battlefield = s.object(id).is_some_and(|o| o.is_on_battlefield());
            let Some(controller) = s.last_known_object(id).map(|o| o.controller) else {
                return Progress::Continue;
            };
            let Some(spirit) = crate::mechanics::endure::spirit(s, n) else {
                return Progress::Continue;
            };
            let token = Effect::CreateTokens {
                player: PlayerRef::Specific(controller),
                token: Box::new(spirit),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            };
            if !on_battlefield {
                // No counters can be put on it: the token.
                queue.push_front(token);
                return Progress::Continue;
            }
            return Progress::Pause {
                player: controller,
                choice: EffectChoice::ChoiceOf {
                    options: vec![
                        Effect::PutCounters {
                            on: what.clone(),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(n),
                        },
                        token,
                    ],
                },
            };
        }
        // Rule 702.110b: the creature sacrificed just now (the last
        // sacrifice recorded) was exploited by the source.
        Effect::Exploited => {
            let sacrifices = crate::event::EventKind::Sacrificed;
            let found = s.history.this_turn.find_last(sacrifices, |e| match e {
                crate::event::GameEvent::Sacrificed {
                    object,
                    player,
                    last_known,
                    ..
                } if *player == ctx.controller => Some((*object, last_known.clone())),
                _ => None,
            });
            if let Some((sacrificed, last_known)) = found {
                triggers::fire(
                    s,
                    crate::event::GameEvent::Exploited {
                        exploiter: ctx.source,
                        sacrificed,
                        player: ctx.controller,
                        last_known,
                    },
                );
            }
        }
        // Rules 702.149a / 702.149c; 702.100a / 702.100d.
        Effect::Train(what) | Effect::Evolve(what) => {
            let evolve = matches!(effect, Effect::Evolve(_));
            let ids: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| !matches!(what, Objects::This) || still_what_it_was(s, ctx, *id))
                .collect();
            for id in ids {
                if put_counters(s, id, &CounterKind::PlusOnePlusOne, 1, ctx.controller) > 0 {
                    let event = if evolve {
                        crate::event::GameEvent::Evolved { object: id }
                    } else {
                        crate::event::GameEvent::Trained { object: id }
                    };
                    triggers::fire(s, event);
                }
            }
        }
        // Rules 702.134a / 702.134c.
        Effect::Mentor(what) => {
            for id in object_ids(s, ctx, what) {
                put_counters(s, id, &CounterKind::PlusOnePlusOne, 1, ctx.controller);
                let event = crate::event::GameEvent::Mentored {
                    mentor: ctx.source,
                    mentored: id,
                };
                triggers::fire(s, event);
            }
        }
        // Rule 702.131a.
        Effect::Ascend => crate::mechanics::ascend::spell_ascend(s, ctx.controller),
        // Rule 701.46a: "if this permanent has no +1/+1 counters on it, put
        // N +1/+1 counters on it" — as though it had none if an effect
        // says so, which this adapt uses up (611.2a).
        Effect::Adapt(n) => {
            if let Some(id) = object_ids(s, ctx, &Objects::This).into_iter().next()
                && let Some(obj) = s.objects.get_mut(&id)
            {
                let ignore = std::mem::take(&mut obj.adapts_as_though_no_counters);
                if ignore || obj.counter(&crate::object::CounterKind::PlusOnePlusOne) == 0 {
                    queue.push_front(Effect::plus_one_counters_on_self(*n));
                }
            }
        }
        Effect::NextAdaptIgnoresCounters(what) => {
            for id in object_ids(s, ctx, what) {
                if let Some(obj) = s.objects.get_mut(&id) {
                    obj.adapts_as_though_no_counters = true;
                }
            }
        }
        Effect::Blight {
            player,
            count,
            optional,
            then,
            otherwise,
        } => {
            let Some(p) = per_player(s, ctx, *player, queue, |p| Effect::Blight {
                player: PlayerRef::Specific(p),
                count: count.clone(),
                optional: *optional,
                then: then.clone(),
                otherwise: otherwise.clone(),
            }) else {
                return Progress::Continue;
            };
            let counters = amount(s, ctx, count).max(0) as u32;
            let candidates = crate::mechanics::blight::blightable(s, p);
            // Rule 701.68b: with none, a player can't blight.
            if candidates.is_empty() {
                if let Some(next) = otherwise {
                    queue.push_front((**next).clone());
                }
                return Progress::Continue;
            }
            // A required blight with a single creature has nothing to choose.
            if !*optional && candidates.len() == 1 {
                blight(s, ctx, p, candidates[0], counters);
                if let Some(next) = then {
                    queue.push_front((**next).clone());
                }
                return Progress::Continue;
            }
            return Progress::Pause {
                player: p,
                choice: EffectChoice::Blight {
                    counters,
                    candidates,
                    optional: *optional,
                    then: then.clone(),
                    otherwise: otherwise.clone(),
                },
            };
        }
        Effect::BecomesCrewed => {
            if s.object(ctx.source).is_some_and(|o| o.is_on_battlefield()) {
                triggers::fire(
                    s,
                    crate::event::GameEvent::Crewed {
                        object: ctx.source,
                        by: ctx.paid_for_cost.len() as u32,
                    },
                );
            }
        }
        // Rule 701.49.
        Effect::Venture | Effect::VentureIntoUndercity => {
            let player = ctx.that_player.unwrap_or(ctx.controller);
            let undercity = *effect == Effect::VentureIntoUndercity;
            if let Some(choice) = crate::mechanics::dungeon::venture(s, player, undercity) {
                return Progress::Pause { player, choice };
            }
        }
        Effect::BecomeMonarch(who) => {
            for player in players(s, ctx, *who) {
                crate::mechanics::monarch::become_(s, player);
            }
        }
        Effect::TakeInitiative(who) => {
            for player in players(s, ctx, *who) {
                crate::mechanics::initiative::take(s, player);
            }
        }
        Effect::Connive { what, count } => {
            let n = amount(s, ctx, count).max(0) as u32;
            // Rule 701.50e: connive 0 is no connive event.
            if n == 0 {
                return Progress::Continue;
            }
            // Rule 701.50b: last known information says who controlled it.
            let mut conniving: Vec<(ObjectId, PlayerId)> = objects_as_known(s, ctx, what)
                .into_iter()
                .filter_map(|id| s.last_known_object(id).map(|o| (id, o.controller)))
                .collect();
            // Rule 701.50c: one at a time, their controllers in APNAP order
            // (each player's own in the order listed).
            let order = s.apnap_order();
            conniving.sort_by_key(|(_, p)| order.iter().position(|q| q == p));
            for (object, player) in conniving.into_iter().rev() {
                queue.push_front(Effect::ConniveOne {
                    object,
                    player,
                    count: n,
                });
            }
        }
        Effect::ConniveOne {
            object,
            player,
            count,
        } => {
            // Rule 614.1a: "if [it] would connive, instead [effect], then it
            // connives" (each such effect once, 614.5, in the order of
            // 616.1).
            let steps = crate::mechanics::connive::replacements(s, *object, *player);
            let p = PlayerRef::Specific(*player);
            let n = Amount::Fixed(*count as i32);
            for step in steps.into_iter().rev() {
                let doing = match step {
                    None => vec![
                        Effect::ConniveFinish {
                            object: *object,
                            player: *player,
                        },
                        Effect::Discard {
                            player: p,
                            count: Some(n.clone()),
                        },
                        Effect::DrawCards {
                            player: p,
                            count: n.clone(),
                        },
                    ],
                    Some((effect, controller, source)) => vec![Effect::InContext {
                        ctx: Box::new(crate::state::ResolutionContext::new(controller, source)),
                        effect: Box::new(effect),
                    }],
                };
                for e in doing {
                    queue.push_front(e);
                }
            }
        }
        Effect::ConniveFinish { object, player } => {
            // Rules 701.50a / 701.50d: a +1/+1 counter for each nonland card
            // discarded this way, on the conniving permanent if it's still
            // there (a new object after leaving, 400.7).
            let nonland = ctx
                .last_moved
                .iter()
                .filter(|id| {
                    s.characteristics_arc(**id)
                        .is_some_and(|c| !c.has_type(crate::card::CardType::Land))
                })
                .count() as u32;
            if nonland > 0 && s.object(*object).is_some_and(|o| o.is_on_battlefield()) {
                put_counters(s, *object, &CounterKind::PlusOnePlusOne, nonland, *player);
            }
            // Rule 701.50f: it connived, even if some of it was impossible.
            triggers::fire(
                s,
                crate::event::GameEvent::Connived {
                    object: *object,
                    player: *player,
                },
            );
        }
        Effect::Explore { what } => {
            // Rule 701.44c: last known information says who controlled it.
            let exploring: Vec<(ObjectId, PlayerId)> = objects_as_known(s, ctx, what)
                .into_iter()
                .filter_map(|id| s.last_known_object(id).map(|o| (id, o.controller)))
                .collect();
            queue.push_front(Effect::ExploreEach(exploring));
        }
        Effect::ExploreEach(left) => {
            // Rule 701.44d: the first player in APNAP order with permanents
            // still to explore chooses one, it explores, and so on.
            let mut left = left.clone();
            let next = s
                .apnap_order()
                .into_iter()
                .find(|p| left.iter().any(|(_, player)| player == p));
            let Some(player) = next else {
                return Progress::Continue;
            };
            let theirs: Vec<ObjectId> = left
                .iter()
                .filter(|(_, p)| *p == player)
                .map(|(id, _)| *id)
                .collect();
            let object = if theirs.len() == 1 {
                theirs[0]
            } else {
                let question = Decision::EffectChoice {
                    player,
                    choice: EffectChoice::ChooseObjects {
                        count: 1,
                        candidates: theirs.clone(),
                        per_type: false,
                        up_to: false,
                        together: vec![],
                        add_to_chosen: false,
                        counter_removed: false,
                        chosen_for: crate::state::ChosenFor::Nothing,
                        counter: None,
                        wanted: None,
                    },
                };
                let chosen = ask(s, question, Shown::Now, |_, answer| match answer {
                    crate::action::GameAction::ChooseObjects { objects, .. } => {
                        match objects.as_slice() {
                            [one] if theirs.contains(one) => Ok(*one),
                            _ => Err(crate::error::InvalidAction::InvalidChoice {
                                reason: msg!("errors-choose-one-candidate"),
                            }),
                        }
                    }
                    _ => Err(crate::error::InvalidAction::NoDecisionPending),
                });
                chosen.unwrap_or(theirs[0])
            };
            left.retain(|(id, _)| *id != object);
            if !left.is_empty() {
                queue.push_front(Effect::ExploreEach(left));
            }
            queue.push_front(Effect::ExploreOne { object, player });
        }
        Effect::ExploreOne { object, player } => {
            // Rule 614.1a: "if [it] would explore, instead [effect], then it
            // explores" / "instead it explores, then it explores again" (each such effect once, 614.5, in the order of
            // 616.1), followed in the replacement's own context so it may
            // ask for choices (a scry).
            let steps = crate::mechanics::explore::replacements(s, *object, *player);
            for step in steps.into_iter().rev() {
                queue.push_front(match step {
                    None => Effect::ExploreReveal {
                        object: *object,
                        player: *player,
                    },
                    Some((effect, controller, source)) => Effect::InContext {
                        ctx: Box::new(crate::state::ResolutionContext::new(controller, source)),
                        effect: Box::new(effect),
                    },
                });
            }
        }
        Effect::ExploreReveal { object, player } => {
            // Rule 701.44a: its controller reveals the top card of their
            // library.
            let Some(top) = s.player(*player).library.first().copied() else {
                // Rule 701.44a: no land card was revealed (an empty
                // library), so the "otherwise" applies: the +1/+1 counter.
                if s.object(*object).is_some_and(|o| o.is_on_battlefield()) {
                    put_counters(s, *object, &CounterKind::PlusOnePlusOne, 1, *player);
                }
                queue.push_front(Effect::ExploreFinish {
                    object: *object,
                    player: *player,
                    revealed: None,
                    land: false,
                });
                return Progress::Continue;
            };
            s.log(msg!(
                "log-explores",
                card = s.name_arg(*object),
                revealed = s.name_arg(top)
            ));
            crate::visibility::show(s, &[top], None, RevealEnds::Effect);
            let land = s
                .characteristics_arc(top)
                .is_some_and(|c| c.has_type(crate::card::CardType::Land));
            queue.push_front(Effect::ExploreFinish {
                object: *object,
                player: *player,
                revealed: Some(top),
                land,
            });
            if land {
                // A land card goes to that player's hand.
                zones::move_object(s, top, Zone::Hand(*player));
            } else {
                // Otherwise a +1/+1 counter on the exploring permanent, if
                // it's still on the battlefield (400.7), and the player may
                // put the revealed card into their graveyard.
                if s.object(*object).is_some_and(|o| o.is_on_battlefield()) {
                    put_counters(s, *object, &CounterKind::PlusOnePlusOne, 1, *player);
                }
                let p = PlayerRef::Specific(*player);
                queue.push_front(Effect::ChooseCards {
                    chooser: p,
                    from: crate::effect::CardSource::TopOfLibraryOf { of: p, count: 1 },
                    filter: ObjectFilter::card_in_library()
                        .with(crate::target::Predicate::ObjectIn(vec![top])),
                    min: 0,
                    max: 1,
                    destination: crate::effect::CardDestination::Graveyard,
                    rest: crate::effect::RestDestination::Stay,
                    together: vec![],
                });
            }
        }
        Effect::ExploreFinish {
            object,
            player,
            revealed,
            land,
        } => {
            // Rule 701.44b: it explored, even if some or all of it was
            // impossible.
            triggers::fire(
                s,
                crate::event::GameEvent::Explored {
                    object: *object,
                    player: *player,
                    revealed: *revealed,
                    land: *land,
                },
            );
        }
        Effect::Clash => {
            // Rule 701.30b: you and an opponent (the opponent, in a
            // two-player game) each clash, in APNAP order (701.30c).
            let Some(opponent) = s.opponents(ctx.controller).first().copied() else {
                return Progress::Continue;
            };
            let players: Vec<PlayerId> = s
                .apnap_order()
                .into_iter()
                .filter(|p| *p == ctx.controller || *p == opponent)
                .collect();
            // Rule 701.30c: each reveals the top card of their library at
            // the same time (a player with an empty library reveals
            // nothing).
            let revealed: Vec<(PlayerId, ObjectId)> = players
                .iter()
                .filter_map(|p| s.player(*p).library.first().map(|c| (*p, *c)))
                .collect();
            let ids: Vec<ObjectId> = revealed.iter().map(|(_, c)| *c).collect();
            if !ids.is_empty() {
                crate::visibility::show(s, &ids, None, RevealEnds::Effect);
            }
            let values: Vec<(PlayerId, u32)> = revealed
                .iter()
                .map(|(p, c)| {
                    let mv = s.characteristics_arc(*c).map_or(0, |ch| ch.mana_value());
                    s.log(msg!(
                        "log-clash-reveals",
                        player = s.player_arg(*p),
                        card = s.name_arg(*c),
                        mana_value = mv as i64
                    ));
                    (*p, mv)
                })
                .collect();
            // Rule 701.30d: a player wins with a card whose mana value is
            // greater than every other card revealed in the clash.
            let winner = values
                .iter()
                .find(|(p, mv)| values.iter().all(|(q, other)| q == p || other < mv))
                .map(|(p, _)| *p);
            queue.push_front(Effect::ClashFinish {
                players: players.clone(),
                winner,
            });
            // Rule 701.30c: then, in APNAP order, each decides where to put
            // their card.
            for (player, card) in revealed.into_iter().rev() {
                queue.push_front(Effect::ClashPlace { player, card });
            }
        }
        Effect::ClashPlace { player, card } => {
            if s.player(*player).library.first() == Some(card) {
                return Progress::Pause {
                    player: *player,
                    choice: EffectChoice::TopOrBottom {
                        card: *card,
                        from_top: None,
                        clash: true,
                    },
                };
            }
        }
        Effect::ClashFinish { players, winner } => {
            if let Some(w) = winner {
                s.log(msg!("log-clash-won", player = s.player_arg(*w)));
            } else {
                s.log(msg!("log-clash-no-winner"));
            }
            // Rule 701.30d; "whenever you clash" triggers once the clash
            // has ended.
            for p in players {
                triggers::fire(
                    s,
                    crate::event::GameEvent::Clashed {
                        player: *p,
                        won: *winner == Some(*p),
                    },
                );
            }
        }
        Effect::Suspect { what, suspected } => {
            // Rules 701.60a-b: only permanents can be suspected; 101.2: one
            // that can't become suspected isn't.
            for id in object_ids(s, ctx, what) {
                if *suspected && s.cant_become_suspected(id) {
                    continue;
                }
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                    && o.suspected != *suspected
                {
                    o.suspected = *suspected;
                    let name = s.name_arg(id);
                    s.log(if *suspected {
                        msg!("log-becomes-suspected", card = name)
                    } else {
                        msg!("log-no-longer-suspected", card = name)
                    });
                }
            }
        }
        Effect::Harness(what) => {
            // Rule 701.64b: only permanents can become harnessed.
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                    && !o.harnessed
                {
                    o.harnessed = true;
                    let name = s.name_arg(id);
                    s.log(msg!("log-becomes-harnessed", card = name));
                }
            }
        }
        Effect::BecomeRenowned(what) => {
            // Rule 702.112b: only permanents can become renowned.
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                    && !o.renowned
                {
                    o.renowned = true;
                    let name = s.name_arg(id);
                    s.log(msg!("log-becomes-renowned", card = name));
                    triggers::fire(s, crate::event::GameEvent::BecameRenowned { object: id });
                }
            }
        }
        Effect::Monstrosity { what, n } => {
            let n = amount(s, ctx, n).max(0) as u32;
            for id in object_ids(s, ctx, what) {
                // Rule 701.37a: a permanent already monstrous gets nothing.
                if !s
                    .object(id)
                    .is_some_and(|o| o.is_on_battlefield() && !o.monstrous)
                {
                    continue;
                }
                crate::engine::resolve::put_counters(
                    s,
                    id,
                    &crate::object::CounterKind::PlusOnePlusOne,
                    n,
                    ctx.controller,
                );
                // Rule 701.37b: it becomes monstrous, even if the counters
                // weren't all put on it.
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                {
                    o.monstrous = true;
                    let name = s.name_arg(id);
                    s.log(msg!("log-becomes-monstrous", card = name));
                    triggers::fire(
                        s,
                        crate::event::GameEvent::BecameMonstrous { object: id, n },
                    );
                }
            }
        }
        Effect::BecomeSolved(what) => {
            // Rule 720.3b: only permanents become solved; one stays solved
            // until it leaves the battlefield.
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                    && !o.solved
                {
                    o.solved = true;
                    let player = o.controller;
                    let name = s.name_arg(id);
                    s.log(msg!("log-becomes-solved", card = name));
                    triggers::fire(
                        s,
                        crate::event::GameEvent::BecameSolved { object: id, player },
                    );
                }
            }
        }
        Effect::BecomeSaddled(what) => {
            // Rule 702.171b: only permanents become saddled.
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id)
                    && o.is_on_battlefield()
                {
                    o.saddled = true;
                    let name = s.name_arg(id);
                    s.log(msg!("log-becomes-saddled", card = name));
                    triggers::fire(s, crate::event::GameEvent::BecameSaddled { object: id });
                }
            }
        }
        Effect::Bent(bending) => {
            let player = ctx.controller;
            triggers::fire(
                s,
                crate::event::GameEvent::Bent {
                    player,
                    bending: *bending,
                },
            );
        }
        // Rule 701.61a: "whenever you forage".
        Effect::Foraged { player } => {
            for p in players(s, ctx, *player) {
                crate::mechanics::forage::foraged(s, p);
            }
        }
        // Rule 701.16a: "whenever you investigate".
        Effect::Investigated { player } => {
            for p in players(s, ctx, *player) {
                triggers::fire(s, crate::event::GameEvent::Investigated { player: p });
            }
        }
        // Rule 702.174c: "whenever you give a gift".
        Effect::GaveGift => {
            let player = ctx.controller;
            s.log(msg!("log-gives-gift", player = s.player_arg(player)));
            triggers::fire(s, crate::event::GameEvent::GaveGift { player });
        }
        // Rules 702.179a-c: a player's speed changes.
        Effect::ChangeSpeed { player, by, floor } => {
            for p in players(s, ctx, *player) {
                crate::mechanics::speed::change(s, p, *by, *floor);
            }
        }
        // Rules 701.54a, 701.54c-d.
        Effect::RingTempts {
            player,
            chosen: false,
        } => {
            let Some(p) = per_player(s, ctx, *player, queue, |p| Effect::RingTempts {
                player: PlayerRef::Specific(p),
                chosen: false,
            }) else {
                return Progress::Continue;
            };
            crate::mechanics::ring::gains_ability(s, p);
            queue.push_front(Effect::RingTempts {
                player: PlayerRef::Specific(p),
                chosen: true,
            });
            let candidates: Vec<ObjectId> = s
                .permanents_controlled_by(p)
                .into_iter()
                .filter(|id| s.is_creature(*id))
                .collect();
            // One creature, or none, leaves nothing to choose.
            if candidates.len() <= 1 {
                ctx.last_chosen = candidates;
                return Progress::Continue;
            }
            return Progress::Pause {
                player: p,
                choice: EffectChoice::ChooseObjects {
                    count: 1,
                    candidates,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                    add_to_chosen: false,
                    counter: None,
                    counter_removed: false,
                    chosen_for: crate::state::ChosenFor::RingBearer,
                    wanted: None,
                },
            };
        }
        Effect::RingTempts {
            player,
            chosen: true,
        } => {
            let bearer = ctx.last_chosen.first().copied();
            for p in players(s, ctx, *player) {
                crate::mechanics::ring::tempted(s, p, bearer);
            }
        }
        // Rule 729.1: rad counters.
        Effect::Radiation => crate::mechanics::rad_counters::radiate(s, ctx.controller),
        // Rule 723.3a: each that can becomes prepared (723.3c: making the
        // copy of its prepare spell in exile).
        Effect::BecomePrepared(what) => {
            for id in object_ids(s, ctx, what) {
                crate::mechanics::prepare::become_prepared(s, id);
            }
        }
        // Rules 717.2a-b: the source's level becomes N.
        Effect::ClassLevelBecomes(level) => {
            if let Some(obj) = s.object_mut(ctx.source)
                && obj.is_on_battlefield()
            {
                obj.class_level = Some(*level);
                let object = ctx.source;
                s.log(msg!(
                    "log-becomes-level",
                    card = s.name_arg(object),
                    level = *level
                ));
                triggers::fire(
                    s,
                    crate::event::GameEvent::LevelBecame {
                        object,
                        level: *level,
                    },
                );
            }
        }
        // Rule 723.3b.
        Effect::Unprepare(what) => {
            for id in object_ids(s, ctx, what) {
                crate::mechanics::prepare::unprepare(s, id);
            }
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}
