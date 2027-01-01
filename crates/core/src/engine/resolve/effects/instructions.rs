//! Instructions about other instructions: in order, if, for each, again, later, and who
//! does what.

use super::super::Progress;
use super::super::context::{amount, condition_holds_with, object_ids, players};
use super::{
    change_x, count_modifying_effects, for_as_long_as, guessed_or_made_piles, impossible,
    last_added_combat, link_to_source, modified_counter_count, this_ability,
};
use crate::ability::{Ability, ProposedEvent};
use crate::effect::{Effect, Objects, PlayerRef};
use crate::engine::ask::{Shown, ask, yes_or_no};
use crate::engine::{triggers, zones};
use crate::i18n::msg;
use crate::ids::ObjectId;
use crate::name::Name;
use crate::state::{
    ContinuousEffect, Decision, DelayedAt, DelayedTrigger, Duration, EffectChoice, GameState,
    Outcome, ResolutionContext,
};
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
        // Rule 608.2c: follow the instructions in the order written.
        Effect::Sequence(effects) => {
            for e in effects.iter().rev() {
                queue.push_front(e.clone());
            }
        }
        // Rule 608.2a (intervening if) and conditional text ("if kicked").
        Effect::If {
            condition,
            then,
            otherwise,
        } => {
            if condition_holds_with(s, condition, ctx) {
                queue.push_front((**then).clone());
            } else if let Some(otherwise) = otherwise {
                queue.push_front((**otherwise).clone());
            }
        }
        // Rule 608.2d: "your choice of" is made now, by the controller.
        Effect::ChoiceOf(options) => {
            // An option that's impossible can't be chosen: counters that
            // can't be removed, a draw by a player who can't draw (121.3a).
            let barred = |e: &Effect| {
                let e = match e {
                    Effect::Worded { effect, .. } => effect,
                    e => e,
                };
                let Effect::RemoveCounters { from, counter, .. } = e else {
                    return false;
                };
                let ids = object_ids(s, ctx, from);
                !ids.is_empty() && ids.iter().all(|id| s.cant_lose_counters(*id, counter))
            };
            let options: Vec<Effect> = options
                .iter()
                .filter(|e| !barred(e) && !impossible(s, ctx, e))
                .cloned()
                .collect();
            if options.len() <= 1 {
                if let Some(only) = options.first() {
                    queue.push_front(only.clone());
                }
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.chooser.or(ctx.that_player).unwrap_or(ctx.controller),
                choice: EffectChoice::ChoiceOf { options },
            };
        }
        // Rule 603.5 / 608.2d: "you may" is decided now, by the controller
        // (121.3: "you may draw" may be chosen with an empty library).
        // "You may" — or, inside "each player ...", "that player may".
        Effect::Optional { effect } => {
            // An option that's impossible can't be chosen.
            if impossible(s, ctx, effect) {
                return Progress::Continue;
            }
            return Progress::Pause {
                player: ctx.chooser.or(ctx.that_player).unwrap_or(ctx.controller),
                choice: EffectChoice::Optional {
                    text: ctx.text.clone(),
                    effect: effect.clone(),
                },
            };
        }
        // "Each player ..." with "that player" bound for the inner effect
        // (rule 101.4: in APNAP order).
        // Rule 101.4: each player in APNAP order, each making their own
        // choices in turn (701.23i: players searching at once choose in
        // APNAP order).
        Effect::ForEachPlayer {
            players: who,
            effect,
        } => {
            let previous = ctx.that_player;
            for p in players(s, ctx, *who).into_iter().rev() {
                queue.push_front(Effect::BindPlayer(previous));
                queue.push_front(crate::name::one_pass(effect));
                queue.push_front(Effect::BindPlayer(Some(p)));
            }
        }
        // Rules 101.4 / 608.2e: everyone decides before anything is done.
        Effect::EachPlayerMay {
            players: who,
            effect,
        } => {
            ctx.who_do.clear();
            let previous = ctx.that_player;
            for p in players(s, ctx, *who) {
                // Rules 701.23 / 101.2, as for `Effect::Optional`.
                ctx.that_player = Some(p);
                if impossible(s, ctx, effect) {
                    continue;
                }
                let question = Decision::EffectChoice {
                    player: p,
                    choice: EffectChoice::Optional {
                        text: ctx.text.clone(),
                        effect: Box::new(as_asked(effect)),
                    },
                };
                match ask(s, question, Shown::Now, |_, answer| yes_or_no(answer)) {
                    Some(true) => ctx.who_do.push(p),
                    Some(false) => {}
                    None => return Progress::Continue,
                }
            }
            ctx.that_player = previous;
            queue.push_front((**effect).clone());
        }
        Effect::BindPlayer(p) => ctx.that_player = *p,
        // Rule 101.4: every player chooses before anything happens.
        Effect::OnceAllHaveChosen(effect) => {
            let theirs = Effect::Sequence(vec![
                Effect::BindPlayer(ctx.that_player),
                (**effect).clone(),
            ]);
            match queue.iter_mut().find_map(|e| match e {
                Effect::WhatTheyChose(chosen) => Some(chosen),
                _ => None,
            }) {
                Some(chosen) => chosen.push(theirs),
                None => queue.push_front((**effect).clone()),
            }
        }
        Effect::WhatTheyChose(chosen) => {
            queue.push_front(Effect::BindPlayer(ctx.that_player));
            for theirs in chosen.iter().rev() {
                queue.push_front(theirs.clone());
            }
        }
        // Rule 701.38.
        Effect::Vote { on, secretly, step } => {
            if let Some((player, choice)) =
                crate::mechanics::vote::step(s, ctx, queue, on, *secretly, step)
            {
                return Progress::Pause { player, choice };
            }
        }
        Effect::ForEachVote { choice, effect } => {
            let previous = ctx.that_player;
            let votes = ctx.votes.iter().rev();
            for vote in votes.filter(|v| v.vote == crate::mechanics::vote::VoteFor::Choice(*choice))
            {
                queue.push_front(Effect::BindPlayer(previous));
                queue.push_front(crate::name::one_pass(effect));
                queue.push_front(Effect::BindPlayer(Some(vote.voter)));
            }
        }
        // Rule 608.2c: once per object, "it" bound to each in turn.
        Effect::ForEachObject { what, effect } => {
            let previous = ctx.affected;
            for id in object_ids(s, ctx, what).into_iter().rev() {
                queue.push_front(Effect::BindAffected(previous));
                queue.push_front(crate::name::one_pass(effect));
                queue.push_front(Effect::BindAffected(Some(id)));
            }
        }
        Effect::BindAffected(id) => ctx.affected = *id,
        // Rules 608.2d / 700.2e: another player makes the choices the
        // effect offers; with no such player (one who left the game), the
        // effect's usual chooser does.
        Effect::ChosenBy { chooser, effect } => {
            let previous = ctx.chooser;
            let p = players(s, ctx, *chooser).first().copied();
            queue.push_front(Effect::BindChooser(previous));
            queue.push_front((**effect).clone());
            queue.push_front(Effect::BindChooser(p.or(previous)));
        }
        Effect::BindChooser(p) => ctx.chooser = *p,
        // Rule 608.2d: the guess is made; what follows it is the
        // controller's to choose.
        Effect::ChooseKind { then, .. } => queue.push_front((**then).clone()),
        Effect::Guess { then, .. } => {
            guessed_or_made_piles(s, ctx, ctx.chooser.unwrap_or(ctx.controller));
            queue.push_front((**then).clone());
            queue.push_front(Effect::BindChooser(None));
        }
        // Rule 608.2c: the player the instruction names performs it, and
        // makes its choices (608.2d).
        Effect::PerformedBy { player, effect } => {
            let (previous, previous_chooser) = (ctx.performer, ctx.chooser);
            let named = players(s, ctx, *player);
            let p = named.first().copied();
            queue.push_front(Effect::BindChooser(previous_chooser));
            queue.push_front(Effect::BindPerformer(previous));
            queue.push_front(Effect::BindPerformers(ctx.performers.clone()));
            queue.push_front((**effect).clone());
            queue.push_front(Effect::BindPerformers(if named.len() > 1 {
                named
            } else {
                vec![]
            }));
            queue.push_front(Effect::BindPerformer(p.or(previous)));
            queue.push_front(Effect::BindChooser(p.or(previous_chooser)));
        }
        Effect::BindPerformer(p) => ctx.performer = *p,
        Effect::BindPerformers(all) => ctx.performers = all.clone(),
        Effect::Repeat { times, effect } => {
            for _ in 0..amount(s, ctx, times).max(0) {
                queue.push_front(crate::name::one_pass(effect));
            }
        }
        Effect::RepeatWhile {
            effect: inner,
            condition,
        } => {
            // Rule 608.2c: a pass of the process begins (`Window::ThisProcess`).
            ctx.process_from = Some(s.history.this_turn.len() as u32);
            queue.push_front(Effect::when(condition.clone(), effect.clone()));
            queue.push_front(crate::name::one_pass(inner));
        }
        // Rule 608.2c: a process that says itself when to repeat.
        Effect::Process(inner) => {
            ctx.process = Some(inner.clone());
            ctx.process_from = Some(s.history.this_turn.len() as u32);
            queue.push_front(crate::name::one_pass(inner));
        }
        Effect::RepeatProcess => {
            if let Some(process) = ctx.process.clone() {
                queue.push_front(Effect::Process(process));
            }
        }
        // Rules 608.2c / 608.2d: the process, then the choice to do it
        // again (by paying, 118.12, when it says so).
        Effect::MayRepeat { effect: inner, pay } => {
            let again = Box::new(effect.clone());
            let ask = match pay {
                None => Effect::Optional { effect: again },
                Some(cost) => Effect::PayOrElse {
                    payer: crate::effect::PlayerRef::Controller,
                    cost: cost.clone(),
                    then: Some(again),
                    otherwise: None,
                },
            };
            queue.push_front(ask);
            queue.push_front(crate::name::one_pass(inner));
        }
        Effect::StartNaming => ctx.start_naming(),
        Effect::Name(_) | Effect::JoinName(_) => ctx.name_done(effect),
        Effect::Call { name, what } => {
            let objects = object_ids(s, ctx, what);
            ctx.call(*name, Outcome::of(objects));
        }
        // Rule 608.2h: determined once.
        Effect::CallAmount { name, amount: n } => {
            let outcome = Outcome {
                count: amount(s, ctx, n),
                ..Outcome::default()
            };
            ctx.call(*name, outcome);
        }
        Effect::Known(known) => {
            for (name, outcome) in known {
                ctx.call(*name, outcome.clone());
            }
        }
        Effect::LastMovedAre(ids) => ctx.last_moved = ids.clone(),
        Effect::LastChosenAre(ids) => ctx.last_chosen = ids.clone(),
        Effect::TrackedAre(ids) => ctx.tracked = ids.clone(),
        Effect::PaidForCostAre(ids) => ctx.paid_for_cost = ids.clone(),
        Effect::LastSacrificedIs(id) => ctx.last_sacrificed = Some(*id),
        Effect::TargetWindow(window) => {
            let all = ctx
                .all_targets
                .take()
                .unwrap_or_else(|| ctx.targets.clone());
            match window {
                Some((start, len)) => {
                    ctx.targets = all.iter().skip(*start).take(*len).cloned().collect();
                    ctx.all_targets = Some(all);
                    ctx.target_window_start = *start;
                }
                None => {
                    ctx.targets = all;
                    ctx.target_window_start = 0;
                }
            }
        }
        // Rule 614.1a: a replacement effect's instructions, in its context.
        Effect::InContext { ctx: inner, effect } => {
            let mut inner = (**inner).clone();
            inner.immediate = ctx.immediate;
            let outer = std::mem::replace(ctx, inner);
            queue.push_front(Effect::RestoreContext(Box::new(outer)));
            queue.push_front((**effect).clone());
        }
        Effect::RestoreContext(outer) => *ctx = (**outer).clone(),
        // Rule 608.2c: named for later text to refer back to.
        Effect::TrackObjects(what) => {
            ctx.tracked = object_ids(s, ctx, what);
        }
        Effect::AtRandom(options) => {
            // Rule 608.2d: no player chooses; among those that apply now.
            let eligible: Vec<Effect> = options
                .iter()
                .filter(|(c, _)| condition_holds_with(s, c, ctx))
                .map(|(_, e)| e.clone())
                .collect();
            if !eligible.is_empty() {
                let i = s.rng.below(eligible.len() as u64) as usize;
                queue.push_front(eligible[i].clone());
            }
        }
        Effect::Delayed {
            at,
            effect,
            targets: specs,
            this_turn,
        } => {
            // Rule 603.7a: a delayed triggered ability, with the objects it
            // refers to fixed now (603.7c); 603.7b: "this turn" ones expire.
            // Rules 603.7d-e: its source is the resolving spell, or the
            // source of the resolving ability, and its controller is whoever
            // controlled that spell or ability as it resolved.
            // The objects the previous instruction moved or created follow
            // the targets ("exile that token at end of combat").
            // Rule 603.7c: "that player" in "that player's next end step"
            // is fixed now; with no such player it would never trigger.
            let step_of = match at {
                DelayedAt::NextEndStepOf(p) | DelayedAt::StepOfNextTurnOf(_, p) => {
                    match players(s, ctx, *p).first() {
                        Some(p) => Some(*p),
                        None => return Progress::Continue,
                    }
                }
                _ => None,
            };
            let targets = ctx
                .targets
                .iter()
                .map(|t| t.unwrap_or(Target::Object(ObjectId(u32::MAX))))
                .chain(ctx.last_moved.iter().map(|id| Target::Object(*id)))
                // What it names stays known until then (608.2h).
                .chain(
                    ctx.known
                        .iter()
                        .filter(|(name, _)| crate::walk::reads_name(effect, *name))
                        .flat_map(|(_, done)| done.objects.iter().map(|id| Target::Object(*id))),
                )
                .collect();
            s.delayed_triggers.push(DelayedTrigger {
                outer_roles: ctx.roles,
                source_found: triggers::this_when_created(s, ctx),
                key: None,
                origin: Some(s.origin_in(ctx)),
                // Rule 701.27g: its source as it is now.
                source_transformations: s
                    .object(ctx.source)
                    .filter(|o| o.is_on_battlefield())
                    .map(|o| o.transformations),
                controller: ctx.controller,
                source: ctx.source,
                source_name: s.name_of(ctx.source),
                // Rule 603.7c: "that creature" in its trigger event is fixed.
                at: match at {
                    // Rule 611.2b: the duration is fixed now; one that
                    // can't start never triggers.
                    DelayedAt::WheneverForAsLongAs { trigger, lasts, .. } => {
                        let Some(duration) = for_as_long_as(s, ctx, lasts) else {
                            return Progress::Continue;
                        };
                        DelayedAt::WheneverForAsLongAs {
                            trigger: ctx.capture(s, trigger),
                            lasts: lasts.clone(),
                            duration: Some(duration),
                        }
                    }
                    // Rule 603.7c: "that turn" is the extra turn just created.
                    DelayedAt::EndStepOfExtraTurn(None) => {
                        DelayedAt::EndStepOfExtraTurn(s.turn.extra_turns.iter().map(|t| t.id).max())
                    }
                    // Rule 603.7c: "that combat" is the combat phase just
                    // created.
                    // The most recently created additional combat phase
                    // (identities are timestamps), one still to be added
                    // after a later main phase included.
                    DelayedAt::BeginningOfAddedCombat(None) => {
                        DelayedAt::BeginningOfAddedCombat(last_added_combat(s))
                    }
                    DelayedAt::NextEndStepOf(_) => {
                        DelayedAt::NextEndStepOf(PlayerRef::Specific(step_of.expect("fixed above")))
                    }
                    DelayedAt::StepOfNextTurnOf(step, _) => DelayedAt::StepOfNextTurnOf(
                        *step,
                        PlayerRef::Specific(step_of.expect("fixed above")),
                    ),
                    // Rule 603.7c: "it", of the objects this instruction is
                    // followed for.
                    DelayedAt::LeavesBattlefield {
                        target: Objects::Affected,
                        to_graveyard,
                        to_exile,
                        elsewhere,
                    } => DelayedAt::LeavesBattlefield {
                        target: Objects::Matching(
                            ObjectFilter::in_zone(crate::target::FilterZone::Any).with(
                                crate::target::Predicate::ObjectIn(
                                    ctx.affected.into_iter().collect(),
                                ),
                            ),
                        ),
                        to_graveyard: *to_graveyard,
                        to_exile: *to_exile,
                        elsewhere: *elsewhere,
                    },
                    // Rules 603.7c / 400.7h: what it waits for ("when you
                    // cast it": the card this resolution names, found as
                    // the spell it becomes; "when it dies").
                    at => ctx.capture(s, at),
                },
                targets,
                // Rule 603.7c: the objects chosen before it was created are
                // the ones it refers to ("unattach it"), and so are the
                // objects the previous instruction moved or created
                // ("sacrifice them": `Objects::LastMoved`).
                effect: {
                    let mut prefix = vec![];
                    // Rule 603.7c: "that player", of those this instruction
                    // is followed for.
                    if ctx.that_player.is_some() {
                        prefix.push(Effect::BindPlayer(ctx.that_player));
                    }
                    if !ctx.known.is_empty() {
                        prefix.push(Effect::Known(ctx.known.clone()));
                    }
                    if !ctx.last_chosen.is_empty() {
                        prefix.push(Effect::LastChosenAre(ctx.last_chosen.clone()));
                    }
                    if !ctx.last_moved.is_empty() {
                        prefix.push(Effect::LastMovedAre(ctx.last_moved.clone()));
                    }
                    if !ctx.tracked.is_empty() {
                        prefix.push(Effect::TrackedAre(ctx.tracked.clone()));
                    }
                    if !ctx.paid_for_cost.is_empty() {
                        prefix.push(Effect::PaidForCostAre(ctx.paid_for_cost.clone()));
                    }
                    if let Some(id) = ctx.last_sacrificed {
                        prefix.push(Effect::LastSacrificedIs(id));
                    }
                    let effect = keeping_this_ability(s, ctx, effect);
                    if prefix.is_empty() {
                        effect
                    } else {
                        prefix.push(effect);
                        Effect::Sequence(prefix)
                    }
                },
                this_turn: *this_turn
                    || matches!(
                        at,
                        DelayedAt::YouNextCast(_)
                            | DelayedAt::TapsForManaThisTurn(_)
                            | DelayedAt::WheneverThisTurn(_)
                    ),
                x: ctx.x,
                target_specs: specs.clone(),
                created_turn: s.turn.number,
            });
        }
        Effect::ReflexiveTrigger { targets, effect } => {
            let effect = keeping_this_ability(s, ctx, effect);
            triggers::queue_reflexive(s, ctx, targets.clone(), effect);
        }
        // Rules 603.12 / 700.2d: "when you do, choose up to that many —",
        // the number known now.
        Effect::ReflexiveModalTrigger {
            modes,
            choose,
            up_to,
        } => {
            let n = amount(s, ctx, choose).max(0) as u32;
            if n > 0 {
                triggers::queue_reflexive(s, ctx, vec![], Effect::Sequence(vec![]));
                if let Some(t) = s.pending_triggers.last_mut() {
                    t.modes = modes.clone();
                    t.modes_choose = n;
                    t.modes_up_to = *up_to;
                }
            }
        }
        Effect::Worded { effect, .. } => queue.push_front((**effect).clone()),
        // Rule 701.55d: one player at a time, in APNAP order.
        Effect::VillainousChoice {
            players: who,
            options,
        } => {
            for player in players(s, ctx, *who).into_iter().rev() {
                queue.push_front(Effect::VillainousChoiceOnce {
                    player,
                    options: options.clone(),
                });
            }
        }
        // Rules 701.55c / 614.1a: an additional time for each effect that
        // says so, the whole process each time.
        Effect::VillainousChoiceOnce { player, options } => {
            let p = *player;
            let mut count: u32 = 1;
            crate::engine::replacement::apply_all(
                s,
                &mut count,
                p,
                crate::target::Target::Player(p),
                |s, count| {
                    msg!(
                        "replacement-event-villainous-choice",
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
                        |event, src| matches!(event, ProposedEvent::VillainousChoice { who } if GameState::who_ok(*who, p, src.controller)),
                    )
                },
                |_, count, instead| *count = modified_counter_count(*count, &instead),
            );
            let (that_player, chooser) = (ctx.that_player, ctx.chooser);
            // Rule 701.55a: that player chooses the option; the choices
            // within it are whose the text says, or the controller's.
            let then = |option: &Effect| {
                let within = Effect::Sequence(vec![
                    Effect::BindChooser(Some(ctx.controller)),
                    crate::name::one_pass(option),
                ]);
                match option {
                    Effect::Worded { text, .. } => Effect::Worded {
                        text: text.clone(),
                        effect: Box::new(within),
                    },
                    _ => within,
                }
            };
            let options: Vec<Effect> = options.iter().map(then).collect();
            for _ in 0..count {
                queue.push_front(Effect::BindChooser(chooser));
                queue.push_front(Effect::BindPlayer(that_player));
                queue.push_front(Effect::ChoiceOf(options.clone()));
                queue.push_front(Effect::BindChooser(Some(p)));
                queue.push_front(Effect::BindPlayer(Some(p)));
            }
        }
        Effect::SetX(value) => {
            ctx.x = amount(s, ctx, value).max(0) as u32;
        }
        Effect::SetXOf { of, value } => {
            let value = amount(s, ctx, value).max(0) as u32;
            for id in object_ids(s, ctx, of) {
                change_x(s, id, |_| value);
            }
        }
        // Rule 611.2a: the effect lasts as long as it says, here until the
        // controller's next turn begins.
        Effect::UntilYourNextTurn(inner) => {
            let duration = Duration::UntilYourNextTurn(ctx.controller);
            with_duration(s, inner, ctx, duration);
        }
        Effect::UntilNextTurnOf {
            player,
            effect: inner,
        } => {
            if let Some(player) = players(s, ctx, *player).first() {
                with_duration(s, inner, ctx, Duration::UntilYourNextTurn(*player));
            }
        }
        // Rule 611.2a: until the end of the controller's next turn.
        Effect::UntilEndOfYourNextTurn(inner) => {
            let duration = Duration::UntilEndOfYourNextTurn {
                player: ctx.controller,
                turn: s.turn.number,
            };
            with_duration(s, inner, ctx, duration);
        }
        Effect::ForAsLongAs {
            condition,
            effect: inner,
        } => {
            let Some(duration) = for_as_long_as(s, ctx, condition) else {
                return Progress::Continue;
            };
            // Rule 611.2b: a duration that never starts does nothing.
            if !zones::duration_holds(s, &duration) {
                return Progress::Continue;
            }
            with_duration(s, inner, ctx, duration);
        }
        Effect::UntilCast {
            card,
            effect: inner,
        } => {
            let card = object_ids(s, ctx, card).first().copied();
            let before = s.next_timestamp;
            let mut inner_queue: VecDeque<Effect> = VecDeque::from([(**inner).clone()]);
            while let Some(e) = inner_queue.pop_front() {
                if !matches!(
                    super::step(s, &e, ctx, &mut inner_queue),
                    Progress::Continue
                ) {
                    break;
                }
            }
            // Rule 611.2a: they last as long as stated.
            if let Some(card) = card {
                for e in effects_since(s, before) {
                    if e.duration == Duration::UntilEndOfTurn {
                        e.duration = Duration::UntilCast(card);
                    }
                }
            }
        }
        Effect::UntilEndOfCombat(inner) => {
            let before = s.next_timestamp;
            let pools: Vec<usize> = s.players.iter().map(|p| p.mana_pool.units.len()).collect();
            let mut inner_queue: VecDeque<Effect> = VecDeque::from([(**inner).clone()]);
            while let Some(e) = inner_queue.pop_front() {
                if !matches!(
                    super::step(s, &e, ctx, &mut inner_queue),
                    Progress::Continue
                ) {
                    break;
                }
            }
            for e in effects_since(s, before) {
                if e.duration == Duration::UntilEndOfTurn {
                    e.duration = Duration::UntilEndOfCombat;
                }
            }
            // "Until end of combat, you don't lose this mana" (rules 106.4,
            // 702.189a): mana kept until end of turn is kept until end of
            // combat instead.
            for (p, from) in s.players.iter_mut().zip(pools) {
                for u in p.mana_pool.units.iter_mut().skip(from) {
                    if u.persistent {
                        u.until_end_of_combat = true;
                    }
                }
            }
        }
        Effect::LinkLastMoved | Effect::Link(_) => {
            let moved: Vec<ObjectId> = match effect {
                Effect::Link(what) => object_ids(s, ctx, what),
                _ => ctx.last_moved.clone(),
            }
            .into_iter()
            .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
            .collect();
            link_to_source(s, ctx.source, |src| {
                src.linked_objects.extend(moved.iter().copied());
            });
        }
        Effect::DoneOnceThisTurn => {
            if let Some(this) = ctx.this_ability()
                && let Some(o) = super::super::source_to_note_on(s, ctx.source)
            {
                o.done_once_this_turn.push(this);
            }
        }
        Effect::OneByOne {
            what,
            doing,
            chosen,
        } => {
            let mut left = object_ids(s, ctx, what);
            let among = |left: Vec<ObjectId>| {
                ObjectFilter::in_zone(crate::target::FilterZone::Any)
                    .with(crate::target::Predicate::ObjectIn(left))
            };
            let next = |left: Vec<ObjectId>, chosen: bool| Effect::OneByOne {
                what: Objects::Matching(among(left)),
                doing: doing.clone(),
                chosen,
            };
            if left.len() > 1 && !*chosen {
                queue.push_front(next(left.clone(), true));
                queue.push_front(Effect::choose_objects(
                    PlayerRef::Controller,
                    among(left),
                    1,
                ));
                return Progress::Continue;
            }
            if !*chosen {
                ctx.last_chosen = left.clone();
            }
            let Some(now) = ctx.last_chosen.first().copied() else {
                return Progress::Continue;
            };
            ctx.call(Name::IN_TURN, Outcome::of(vec![now]));
            left.retain(|id| *id != now);
            if !left.is_empty() {
                queue.push_front(next(left, false));
            }
            queue.push_front(crate::name::one_pass(doing));
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// What an `Effect::EachPlayerMay` offers, as put to one of the players:
/// "each player who does" is them.
fn as_asked(effect: &Effect) -> Effect {
    struct You;
    impl crate::walk::Visitor for You {
        fn effect(&mut self, e: &mut Effect) -> bool {
            if let Effect::ForEachPlayer {
                players: PlayerRef::EachWhoDoes,
                effect,
            } = e
            {
                *e = (**effect).clone();
            }
            true
        }
        fn player(&mut self, p: &mut PlayerRef) -> bool {
            if matches!(p, PlayerRef::EachWhoDoes | PlayerRef::ThatPlayer) {
                *p = PlayerRef::Controller;
            }
            true
        }
    }
    let mut asked = effect.clone();
    crate::walk::Walk::walk(&mut asked, &mut You);
    asked
}

/// Rules 603.12 / 603.7 / 707.9a: `effect`, which a reflexive or delayed
/// triggered ability this one creates will follow: "becomes a copy of
/// [...], except it has this ability" means the ability that created it.
fn keeping_this_ability(s: &GameState, ctx: &ResolutionContext, effect: &Effect) -> Effect {
    struct Keep(Option<Ability>);
    impl crate::walk::Visitor for Keep {
        // An ability it quotes says "this ability" of itself.
        fn ability(&mut self, _: &mut Ability) -> bool {
            false
        }
        fn effect(&mut self, e: &mut Effect) -> bool {
            if let Effect::BecomeCopy {
                except,
                keep_this_ability: keep @ true,
                ..
            } = e
                && let Some(a) = &self.0
            {
                *keep = false;
                except.add_abilities.push(a.clone());
            }
            true
        }
    }
    let mut effect = effect.clone();
    crate::walk::Walk::walk(&mut effect, &mut Keep(this_ability(s, ctx)));
    effect
}

/// The continuous effects created since the timestamp `before` (an effect
/// beginning may end earlier ones, so not by their place in the list).
fn effects_since(s: &mut GameState, before: u64) -> impl Iterator<Item = &mut ContinuousEffect> {
    s.continuous_effects
        .iter_mut()
        .filter(move |e| e.timestamp >= before)
}

/// Rules 611.2a-b: the continuous effects `inner` creates "until end of
/// turn" last for `duration` instead.
fn with_duration(
    s: &mut GameState,
    inner: &Effect,
    ctx: &mut ResolutionContext,
    duration: Duration,
) {
    let before = s.next_timestamp;
    let mut inner_queue: VecDeque<Effect> = VecDeque::from([inner.clone()]);
    while let Some(e) = inner_queue.pop_front() {
        if !matches!(
            super::step(s, &e, ctx, &mut inner_queue),
            Progress::Continue
        ) {
            break;
        }
    }
    for e in effects_since(s, before) {
        if matches!(e.duration, Duration::UntilEndOfTurn | Duration::Permanent) {
            e.duration = duration.clone();
        }
    }
}
