//! Resolving spells and abilities (rule 608) and executing effects (609).
//!
//! Rules implemented here:
//! - 608.1: the top of the stack resolves when all players pass (see
//!   `priority`); 608.2: instants, sorceries and abilities follow their
//!   instructions; 608.2a / 603.4: an intervening "if" is re-checked;
//!   608.2b / 608.3b: targets are re-checked and the spell fizzles if all are
//!   illegal; 608.2c: instructions in written order (`Effect::Sequence`);
//!   608.2d: choices made while resolving pause the game for the choosing
//!   player (`Decision::EffectChoice`) and resolution continues afterwards;
//!   608.2h: game information is read once, as the effect applies, and a
//!   source that has left uses last known information (113.7a); 608.2n:
//!   instants and sorceries go to the graveyard; 608.3 / 608.3a: permanent
//!   spells enter the battlefield under their controller's control; 608.3c:
//!   an Aura enters attached to what it targeted.
//! - 609.1-609.3, 610.1: one-shot effects do what they say and then are
//!   over (405.6 / 405.6a: effects never use the stack themselves; a
//!   delayed trigger they create does); 611.1-611.2, 611.2a-c: effects "until end of turn" from resolved
//!   spells and abilities are continuous effects whose affected set is
//!   locked in when they begin.
//! - 603.5: "you may" is decided as the ability resolves.
//! - 614.1a: "instead" replacement effects that multiply tokens, counters
//!   and life gained; 702.34a: a flashback spell is exiled
//!   as it leaves the stack.
//! - 707.2 / 111.5: a token copy has the copiable values of the original.
//! - Keyword actions: 701.3a attach, 701.6a counter, 701.7a create, 701.8a
//!   destroy, 701.9a-b discard, 701.13a exile, 701.14a-d fight, 701.17a mill,
//!   701.20a reveal, 701.21a sacrifice, 701.22a scry, 701.23a search,
//!   701.24a shuffle, 701.25a surveil, 701.26a-b tap and untap.
//!
//! Submodules: `context` (what a resolving spell or ability knows: its
//! targets, amounts, conditions), `effects` (executing each instruction),
//! `choices` (continuing after a player answers a mid-resolution choice).

mod capture;
pub(crate) mod choices;
mod context;
mod effects;
mod mana_of_each;

pub(crate) use choices::{
    answer_cast_copy, answer_name, answer_objects, answer_option, answer_pay_cost,
    answer_play_land, answer_targets,
};
pub(crate) use context::{
    ThisWay, amount, condition_holds, condition_holds_with, defending_player,
    defending_player_of_source, object_ids, players,
};
pub(crate) use effects::{
    CountersFrom, add_combat_and_main_phase, add_continuous_with, apply_optional,
    attach_to_a_player, attack_options, attack_options_of, chose_at_random, coins_come_up_heads,
    doubled_counters, end_lapsed_stack_durations, fire_milled, grant_ability_until_end_of_turn,
    grant_keyword_until_end_of_turn, grant_until_end_of_turn, guessed_or_made_piles, is_any_card,
    main_phase_number, mill, modified_counter_count, optional_replacement, put_counters,
    put_counters_from, remove_counters, remove_counters_from, times_flipped,
};
pub(crate) use mana_of_each::{answer as answer_mana_ability, check as check_mana_ability};

use crate::engine::ask::{Shown, ask, decide, stopped};
use crate::engine::asker::{Asker, ChosenTargets};
use effects::step;

use crate::effect::Effect;
use crate::engine::{targets, zones};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::stack::{StackEntry, StackSource};
use crate::state::{
    Decision, EffectChoice, GameState, Outcome, PausedResolution, ResolutionContext,
};
use crate::target::Target;
use crate::zone::Zone;
use std::collections::VecDeque;

pub(crate) fn resolve(s: &mut GameState, entry: StackEntry) {
    let source = entry.source_object();
    // Rules 608.2b / 608.3b: re-check targets (including how they relate
    // to each other, such as "attached to that creature"); if all are illegal the spell
    // or ability doesn't resolve ("fizzles"). Partially illegal targets
    // are simply skipped by the effects that use them.
    // One slot per spec; an "any number of targets" last spec (115.7f /
    // 601.2d) absorbs every extra chosen target.
    let specs = &entry.target_specs;
    let slots = if specs.last().is_some_and(|spec| spec.any_number) {
        specs.len().max(entry.targets.len())
    } else {
        specs.len()
    };
    let mut legal: Vec<Option<Target>> = (0..slots)
        .map(|i| {
            let spec = &specs[i.min(specs.len() - 1)];
            // Rule 601.2c: a target described by an earlier one ("creature
            // they control") is checked against that one.
            let spec = &targets::as_rechecked(spec);
            entry.targets.get(i).copied().filter(|t| {
                targets::is_legal_target(
                    s,
                    spec,
                    *t,
                    Asker::new(entry.controller, Some(source))
                        .choosing(ChosenTargets::These(&entry.targets)),
                    entry.targeted_by(),
                ) && targets::related_target_ok(s, spec, *t, &entry.targets)
            })
        })
        .collect();
    // Rule 608.2b: a target defined by another ("target Equipment attached
    // to that creature") needs information about that target; once it's
    // illegal, so is this one (Fiery Annihilation's ruling).
    for i in 0..slots {
        let spec = &specs[i.min(specs.len() - 1)];
        if spec.attached_to_target.is_some_and(|j| {
            j < slots
                && legal[j].is_none()
                && matches!(entry.targets.get(j), Some(Target::Object(_)))
        }) {
            legal[i] = None;
        }
    }
    // Rule 608.2b: "controlled by the same player" / "by different players"
    // describes both targets, so once it's untrue neither is legal (Run Away
    // Together's ruling). One that's gone still counts, by its last known
    // controller.
    let controller = |t: Option<&Target>| match t {
        Some(Target::Object(id)) => s.last_known_object(*id).map(|o| o.controller),
        _ => None,
    };
    for i in 0..slots.min(entry.targets.len()) {
        let spec = &specs[i.min(specs.len() - 1)];
        let mine = controller(entry.targets.get(i));
        for (other, same) in [
            (spec.same_controller_as, true),
            (spec.different_controller_from, false),
        ] {
            if let Some(j) = other
                && let Some(theirs) = controller(entry.targets.get(j))
                && mine.is_some_and(|mine| (mine == theirs) != same)
            {
                legal[i] = None;
                legal[j] = None;
            }
        }
    }
    // Rule 608.2b: requirements on the targets as a whole that make each
    // of them legal ("that share no creature types").
    if specs.iter().any(|spec| !spec.together.is_empty()) {
        let ctx = ResolutionContext::for_entry(&entry, source, legal.clone());
        targets::recheck_together(s, specs, &mut legal, &ctx);
    }
    // Rule 608.2k: the object the trigger condition referred to is still
    // affected even if its characteristics changed (it isn't rechecked). A
    // delayed or reflexive trigger's creator's targets follow its own; they
    // aren't targets of it (rule 115.10a).
    legal.extend(entry.extra_targets.iter().map(|t| Some(*t)));
    let chosen = entry.targets.len().min(slots);
    let all_illegal = chosen > 0
        && legal[..chosen].iter().all(Option::is_none)
        && !specs.iter().any(|spec| spec.resolves_without);
    // Rules 702.103e / 608.3b: a bestowed Aura spell whose target is
    // illegal ceases to be bestowed and resolves as a creature spell.
    if all_illegal
        && let StackSource::Spell(id) = entry.source
        && s.object(id).is_some_and(|o| o.bestowed)
    {
        crate::mechanics::bestow::cease(s, id);
    } else if all_illegal
        && let StackSource::Spell(id) = entry.source
        && s.object(id).is_some_and(|o| o.mutating)
    {
        // Rules 702.140b / 608.3b: so does a mutating creature spell.
        crate::mechanics::mutate::cease(s, id);
    } else if all_illegal {
        s.log(msg!("log-fizzles", card = s.entry_name(&entry)));
        if let StackSource::Spell(id) = entry.source {
            leave_stack(s, id, entry.flashback);
        }
        return;
    }

    // Rule 611.2a: it resolves: "while that spell is resolving" effects
    // apply.
    let while_it_resolves = |d: &crate::state::Duration| {
        matches!(d, crate::state::Duration::WhileResolving { spell, .. }
            if StackSource::Spell(*spell) == entry.source)
    };
    if s.continuous_effects
        .iter()
        .any(|e| while_it_resolves(&e.duration))
    {
        for e in &mut s.continuous_effects {
            if while_it_resolves(&e.duration)
                && let crate::state::Duration::WhileResolving { began, .. } = &mut e.duration
            {
                *began = true;
            }
        }
    }
    let ctx = ResolutionContext::for_entry(&entry, source, legal);
    match entry.source {
        StackSource::Spell(id) => {
            let Some(obj) = s.object(id) else { return };
            // The spell's current text (rule 612.1: a text-changing effect
            // may have changed what its instructions say).
            let card = s
                .characteristics_arc(id)
                .unwrap_or_else(|| obj.card.clone());
            let owner = obj.owner;
            // Rule 708.2: a face-down spell has no name; it's logged as
            // "a face-down spell".
            s.log(msg!("log-resolves", card = s.name_arg(id)));
            // Keywords' instructions after the spell's own (paradigm, rule
            // 702.192a), decided before this resolution is recorded.
            let keyword_instructions = if card.is_permanent_card() {
                vec![]
            } else {
                crate::mechanics::spell_resolution_instructions(s, id, &card, entry.controller)
            };
            crate::mechanics::spell_resolved(s, &card, entry.controller);
            // Rules 608.3d / 702.140c: a mutating creature spell merges with
            // its target.
            if s.object(id).is_some_and(|o| o.mutating)
                && let Some(Target::Object(host)) = ctx.targets.first().copied().flatten()
            {
                crate::mechanics::mutate::resolve(s, id, host, entry.controller);
                return;
            }
            if card.is_permanent_card() {
                if card.enchant_player().is_some() || card.enchant_filter().is_some() {
                    // Rules 608.3c / 702.5d: an Aura enters attached to its
                    // target, an object or a player.
                    if let Some(host) = ctx.targets.first().copied().flatten() {
                        zones::move_aura_spell_to_battlefield(
                            s,
                            id,
                            entry.controller,
                            entry.kicked > 0,
                            host,
                        );
                    }
                } else {
                    // Rule 608.3a: a permanent spell enters the battlefield
                    // under its controller's control (artifacts 301.2,
                    // creatures 302.2, enchantments 303.2, planeswalkers
                    // 306.2).
                    zones::move_to_battlefield(s, id, entry.controller, entry.kicked > 0);
                }
                // Rule 608.3e: one that can't be put onto the battlefield
                // (303.4g: an Aura with no legal target; 614.17d) goes to its
                // owner's graveyard.
                if s.object(id).is_some_and(|o| o.zone == Zone::Stack) {
                    zones::move_object(s, id, Zone::Graveyard(owner));
                }
            } else {
                // Rule 702.47c: with cards spliced onto it, the targets of its
                // own text are only some of those announced.
                let (own_start, own_len) =
                    crate::mechanics::splice::own_targets(&card, &entry.target_specs);
                let effect = card.spell_ability().map(|a| match entry.mode {
                    // Rule 700.2a: the chosen mode's effect.
                    Some(m) => a
                        .modes
                        .get(m)
                        .map(|m| m.effect.clone())
                        .unwrap_or(Effect::Sequence(vec![])),
                    // Rule 700.2d: several modes (a repeated one as if it
                    // appeared that many times), each seeing its own
                    // targets; in the order written (608.2c, checked as it
                    // was cast).
                    None if !entry.modes.is_empty() => {
                        let mut effects = vec![];
                        let mut start = own_start;
                        for (i, m) in entry.modes.iter().enumerate() {
                            let Some(mode) = a.modes.get(*m) else {
                                continue;
                            };
                            // Rule 601.2c: the last mode's variable number
                            // of targets ("up to three target cards") are
                            // all the targets left.
                            let len = if i + 1 == entry.modes.len() {
                                own_len.saturating_sub(start - own_start)
                            } else {
                                mode.targets.len()
                            };
                            effects.push(Effect::TargetWindow(Some((start, len))));
                            effects.push(mode.effect.clone());
                            effects.push(Effect::TargetWindow(None));
                            start = start.saturating_add(len);
                        }
                        Effect::Sequence(effects)
                    }
                    None => a.effect.clone(),
                });
                // Rules 702.47b-c: then what the spliced cards say.
                let effect =
                    crate::mechanics::splice::instructions(&card, &entry.target_specs, effect);
                // Rule 702.174j: a gift's effect before the rest.
                let before = crate::mechanics::spell_instructions_before(s, id, &card);
                // Rule 707.10: its instructions may copy the spell itself
                // ("they may copy this spell"), with the choices made for it.
                s.left_stack.push(entry.clone());
                let instructions = before
                    .into_iter()
                    .chain(effect)
                    .chain(keyword_instructions)
                    .collect();
                run(s, instructions, ctx, Some((id, entry.flashback)));
            }
        }
        StackSource::Ability {
            source,
            source_name,
            effect,
        } => {
            s.log(msg!(
                "log-ability-resolves",
                source = crate::mechanics::face_down::name_arg(&source_name)
            ));
            // Rule 603.2h: "do this only once each turn": an instance that
            // triggered before the action was done this turn resolves with
            // no effect once it has been done.
            let done_already = ctx.this_ability().is_some_and(|this| {
                s.noted_on(source)
                    .is_some_and(|o| o.done_once_this_turn.contains(&this))
            });
            if done_already {
                run(s, vec![], ctx, None);
                return;
            }
            // "If this is the Nth time this ability has resolved this turn".
            if let Some(this) = ctx.this_ability()
                && let Some(obj) = source_to_note_on(s, source)
            {
                let times = &mut obj.ability_resolutions_this_turn;
                match times.iter_mut().find(|(a, _)| *a == this) {
                    Some((_, n)) => *n += 1,
                    None => times.push((this, 1)),
                }
            }
            run(s, vec![*effect], ctx, None);
        }
    }
}

/// Rule 113.7a: a resolving ability's source, to note something on it: the
/// times the ability has resolved this turn, a choice made as it resolves
/// (608.2d). Once that permanent has left the battlefield this turn, it's
/// kept on its last known information, where the ability reads it.
pub(crate) fn source_to_note_on(
    s: &mut GameState,
    source: ObjectId,
) -> Option<&mut crate::object::GameObject> {
    let on_battlefield = s.object(source).is_some_and(|o| o.is_on_battlefield());
    if !on_battlefield && s.last_known.contains_key(&source) {
        return s.last_known.get_mut(&source).map(|o| &mut **o);
    }
    s.object_mut(source)
}

impl ResolutionContext {
    /// The context a stack entry resolves with: its controller, X, kicker,
    /// what it sacrificed as a cost, and its targets as re-checked on
    /// resolution (rule 608.2b; `None` for one that became illegal).
    fn for_entry(entry: &StackEntry, source: ObjectId, targets: Vec<Option<Target>>) -> Self {
        ResolutionContext {
            targets,
            x: entry.x,
            kicked: entry.kicked,
            event_amount: entry.event_amount,
            event_excess: entry.event_excess,
            event_mana: entry.event_mana.clone(),
            votes: entry.votes.clone(),
            event_counters: entry.event_counters.clone(),
            last_sacrificed: entry.sacrificed_for_cost.last().copied(),
            paid_for_cost: entry.sacrificed_for_cost.clone(),
            ability_index: entry.ability_index,
            ability_identity: entry.ability_identity.clone(),
            triggered_keyword: crate::mechanics::triggered_keyword(entry),
            granted_by: entry.granted_by,
            mana_spent: entry.mana_spent.clone(),
            mana_spent_snow: entry.mana_spent_snow.clone(),
            mana_spent_sources: entry.mana_spent_sources.clone(),
            roles: entry.roles,
            ride_along: entry.extra_targets.len(),
            target_window_start: 0,
            target_instances: targets::instances(&entry.target_specs, entry.targets.len()),
            source_transformations: entry.source_transformations,
            spell: entry.is_spell(),
            triggered: entry.triggered,
            this_found: entry.source_found,
            chosen_targets: entry.targets.clone(),
            text: entry.text.clone(),
            created_by: entry.created_by.clone(),
            triggering_targets: entry.triggering_targets.clone(),
            ..ResolutionContext::new(entry.controller, source)
        }
    }
}

/// Rule 405.1: the card of a spell an effect moves off the stack ("return
/// target spell to its owner's hand", "put it on top of its owner's
/// library") takes its stack entry with it. When `id` is a spell on the
/// stack, removes its entry and returns whether it was cast with flashback
/// (702.34a: then it's exiled instead of going anywhere else); `None` when
/// it isn't a spell on the stack.
pub(crate) fn take_spell_off_stack(s: &mut GameState, id: ObjectId) -> Option<bool> {
    Some(s.take_spell_entry(id)?.flashback)
}

/// Rules 608.2n / 304.2 / 307.2: an instant or sorcery leaving the stack
/// goes to its owner's graveyard, or into exile if it was cast with
/// flashback (702.34a), its harmonize cost paid (702.180a) or its beam me
/// up cost paid (702.196a). Rule 400.7g:
/// flashback an effect granted to the card still applies to the spell it
/// became, so that spell is exiled too (the stack entry remembers how it
/// was cast).
pub(crate) fn leave_stack(s: &mut GameState, id: ObjectId, flashback: bool) {
    if let Some(owner) = s.object(id).map(|o| o.owner) {
        if flashback {
            s.log(msg!("log-exiled-leaving-stack", card = s.name_arg(id)));
            zones::move_object(s, id, Zone::Exile);
        } else {
            zones::move_object(s, id, Zone::Graveyard(owner));
        }
    }
}

#[allow(clippy::large_enum_variant)]
enum Progress {
    Continue,
    /// Rule 608.2d: stop and ask `player`.
    Pause {
        player: PlayerId,
        choice: EffectChoice,
    },
}

/// Follows `effects` in order (rule 608.2c), asking each choice as it comes
/// (608.2d), and ends the resolution, of `spell` if it's one's (and whether
/// it was cast with flashback).
fn run(
    s: &mut GameState,
    effects: Vec<Effect>,
    ctx: ResolutionContext,
    spell: Option<(ObjectId, bool)>,
) {
    // Rule 603.2: events while its instructions are followed were caused
    // by this spell or ability ("a spell or ability an opponent controls
    // causes ..."), marked with its controller.
    let outer = s.resolving.replace(resolving(&ctx));
    let ability = (ctx.source, ctx.ability_index, ctx.event_amount);
    let done = run_instructions(s, effects, ctx);
    let resolved = done.is_some();
    if resolved {
        finish_resolution(s, spell);
    }
    s.resolving = outer;
    // Rule 605.1b: mana that an ability other than a mana ability had a
    // player add ("when this land enters, add one mana of any color").
    if let Some(done) = done.filter(|d| spell.is_none() && !d.mana_produced.is_empty()) {
        let (source, player) = (done.source, done.controller);
        let choices = Default::default();
        crate::engine::triggers::made_mana(
            s,
            source,
            player,
            &done.mana_produced,
            None,
            None,
            &choices,
        );
    }
    if resolved && spell.is_none() {
        crate::mechanics::saga::ability_resolved(s, ability);
    }
}

/// What `ctx` resolves.
pub(crate) fn resolving(ctx: &ResolutionContext) -> crate::state::Resolving {
    crate::state::Resolving {
        controller: ctx.controller,
        source: ctx.source,
        spell: ctx.spell,
        triggered: ctx.triggered,
        targets: ctx.chosen_targets.clone(),
        text: ctx.text.clone(),
        created_by: ctx.created_by.clone(),
        ability_index: ctx.ability_index,
        triggered_keyword: ctx.triggered_keyword,
    }
}

/// Rule 122.6: "put a flying counter and a +1/+1 counter on [these]" is one
/// instruction, though each kind of counter is an effect of its own.
fn one_instruction(before: Option<&Effect>, next: &Effect) -> bool {
    matches!(
        (before, next),
        (
            Some(Effect::PutCounters { on: a, counter: x, .. }),
            Effect::PutCounters { on: b, counter: y, .. },
        ) if a == b && x != y
    )
}

/// Follows `effects`; `None` when nothing more is to be done: a question is
/// still to be answered (`ask::stopped`), or the game restarted.
fn run_instructions(
    s: &mut GameState,
    effects: Vec<Effect>,
    mut ctx: ResolutionContext,
) -> Option<ResolutionContext> {
    let mut queue: VecDeque<Effect> = effects.into();
    // Rule 608.2c: what it does "this way" is what happens from here on.
    ctx.events_from
        .get_or_insert(s.history.this_turn.len() as u32);
    let mut done: Option<Effect> = None;
    loop {
        // Rules 608.2c / 614.12a: a permanent an instruction put onto the
        // battlefield has entered, the choices it's entering with made,
        // before the next instruction, and before the spell leaves the stack
        // (608.2n).
        zones::finish_entering(s);
        if stopped(s) {
            return None;
        }
        let Some(effect) = queue.pop_front() else {
            return Some(ctx);
        };
        // Rules 608.2c / 603.2c: each instruction is a new event.
        if !one_instruction(done.as_ref(), &effect) {
            if done.is_some() {
                crate::engine::triggers::check_state_triggers_between_instructions(s);
            }
            crate::engine::history::new_group(s);
        }
        let progress = step(s, &effect, &mut ctx, &mut queue);
        done = Some(effect);
        // Rules 104.1 / 728.1: the game restarted; this resolution ends with
        // it (what's left of the effect is the new game's, 728.4).
        if stopped(s) || s.status == crate::state::GameStatus::Mulligans {
            return None;
        }
        // Rule 610.3d: an instruction that ended several "until" durations
        // at once returns their cards together, once it's done.
        zones::return_until_exiled(s);
        if let Progress::Pause { player, choice } = progress {
            (ctx, queue) = choose(s, ctx, queue, player, choice, decide)?;
        }
    }
}

/// Rule 608.2d: asks `player` the `choice` an instruction of `ctx` leaves to
/// them (`queue`: the instructions left), and does what the answer says,
/// with each choice it leads to. Returns what goes on, or `None` when a
/// question is still to be answered. `decide`: how it's asked.
fn choose(
    s: &mut GameState,
    ctx: ResolutionContext,
    queue: VecDeque<Effect>,
    player: PlayerId,
    choice: EffectChoice,
    decide: impl FnOnce(&mut GameState) -> bool,
) -> Option<(ResolutionContext, VecDeque<Effect>)> {
    // A choice may come up while another resolution is asking.
    let outer = (s.pending.take(), s.paused_resolution.take());
    s.paused_resolution = Some(PausedResolution {
        ctx,
        remaining: queue.into(),
    });
    s.pending = Some(Decision::EffectChoice { player, choice });
    if !decide(s) {
        return None;
    }
    let paused = s.paused_resolution.take()?;
    (s.pending, s.paused_resolution) = outer;
    Some((paused.ctx, paused.remaining.into()))
}

/// Ends a resolution, of `spell` (and whether it was cast with flashback).
/// Rule 608.2m: a spell that left the stack while resolving (it's no longer
/// the object it was) has still resolved fully; there's nothing to move.
fn finish_resolution(s: &mut GameState, spell: Option<(ObjectId, bool)>) {
    // Rule 508.4: an instruction putting creatures onto the battlefield
    // attacking ends with the resolution at the latest.
    s.entering_attacking = None;
    // Rule 615.12: "the damage can't be prevented" ends with it.
    crate::engine::zones::end_effects_where(s, |e| {
        e.duration == crate::state::Duration::UntilResolved
    });
    // Rules 608.2n / 603.2c: the spell leaving the stack is a step of its
    // own, after its instructions: a permanent they removed no longer
    // applies to it.
    crate::engine::history::new_group(s);
    if let Some((object, _)) = spell
        // Rule 603.7c: epic's delayed ability still copies it.
        && !s.delayed_trigger_refers_to(object)
    {
        s.left_stack.retain(|e| e.source_object() != object);
    }
    if let Some((object, flashback)) = spell
        && !crate::mechanics::resolved_spell_destination(s, object, flashback)
        && (flashback || !exile_as_it_resolves(s, object))
        && (flashback || !to_hand_as_it_resolves(s, object))
    {
        leave_stack(s, object, flashback);
    }
}

/// Rules 608.2n / 614.1a: "exile [it] instead of putting it into your
/// graveyard as it resolves" (`ContinuousEffectKind::ExileAsItResolves`):
/// the card goes to exile with the effect's counters on it (122.1).
/// Returns whether such an effect moved it.
fn exile_as_it_resolves(s: &mut GameState, spell: ObjectId) -> bool {
    let found: Vec<_> = s
        .continuous_effects
        .iter()
        .filter_map(|e| match &e.kind {
            crate::state::ContinuousEffectKind::ExileAsItResolves {
                counters,
                plotted,
                if_you_do,
                may,
            } if e.affected.contains(&spell) => Some((
                counters.clone(),
                *plotted,
                if_you_do.clone(),
                e.origin.as_ref().map(|o| o.source),
                *may,
            )),
            _ => None,
        })
        .collect();
    let Some(name) = s
        .object(spell)
        .filter(|o| o.zone == Zone::Stack)
        .map(|o| o.card.name.clone())
    else {
        return false;
    };
    // Rule 614.1a: "you may exile it instead": each asked in turn until one
    // applies.
    let Some((counters, plotted, if_you_do, origin, _)) =
        found.into_iter().find(|(_, _, _, _, may)| {
            may.is_none_or(|player| {
                let question = Decision::OptionalReplacement {
                    player,
                    object: spell,
                    name: name.clone(),
                    instead: Box::new(crate::ability::Instead::Exile),
                };
                ask(s, question, Shown::Now, |_, answer| {
                    crate::engine::ask::yes_or_no(answer)
                }) == Some(true)
            })
        })
    else {
        return false;
    };
    s.log(msg!("log-exiled-instead", card = s.name_arg(spell)));
    let card = zones::move_object(s, spell, Zone::Exile);
    s.continuous_effects.retain(|e| {
        !(matches!(
            e.kind,
            crate::state::ContinuousEffectKind::ExileAsItResolves { .. }
        ) && e.affected.contains(&spell))
    });
    if let Some(card) = card {
        let controller = s.object(card).map_or(PlayerId(0), |o| o.owner);
        for (counter, n) in counters {
            put_counters(s, card, &counter, n, controller);
        }
        // Rule 702.170c: "if you do, it becomes plotted".
        if plotted {
            crate::mechanics::plot::become_plotted(s, card);
        }
        // Rules 608.2n / 603.7: "if you do, [return it ...]".
        if let Some((controller, then)) = if_you_do {
            let mut ctx = ResolutionContext::new(controller, origin.unwrap_or(card));
            ctx.last_moved = vec![card];
            ctx.call(Name::EXILED, Outcome::of(vec![card]));
            execute(s, &then, &ctx);
        }
    }
    true
}

/// Rules 608.2n / 614.1a: "put [it] into your hand instead of into your
/// graveyard as it resolves" (`StaticAbility::ToHandAsItResolves`, which
/// the spell has): the card goes to its owner's hand. Returns whether it
/// moved it.
fn to_hand_as_it_resolves(s: &mut GameState, spell: ObjectId) -> bool {
    let Some(owner) = s
        .object(spell)
        .filter(|o| o.zone == Zone::Stack)
        .map(|o| o.owner)
    else {
        return false;
    };
    let has = s.ability_list(spell).iter().any(|a| {
        matches!(
            a,
            crate::ability::Ability::Static(crate::ability::StaticAbility::ToHandAsItResolves)
        )
    });
    if !has {
        return false;
    }
    s.log(msg!("log-to-hand-instead", card = s.name_arg(spell)));
    zones::move_object(s, spell, Zone::Hand(owner));
    true
}

/// Rule 614.1a: follows an effect that happens instead of an event under way,
/// in its own context, as part of the instruction or turn-based action the
/// event was part of.
pub(crate) fn follow_instead(s: &mut GameState, effect: Effect, ctx: ResolutionContext) {
    // Rule 603.2: what an effect in place of a turn-based action does, its
    // ability causes.
    let outer = s.resolving.clone();
    s.resolving.get_or_insert_with(|| resolving(&ctx));
    run_instructions(s, vec![effect], ctx);
    s.resolving = outer;
}

/// Follows an effect at once, in the middle of something else (a mana
/// ability, rule 605.3b; what happens with an event, 614.1a), asking each
/// choice it leaves to a player.
pub(crate) fn execute(
    s: &mut GameState,
    effect: &Effect,
    ctx: &ResolutionContext,
) -> ResolutionContext {
    follow(s, effect, ctx, decide)
}

/// Follows `effect` in place of or with an event under way, asking its
/// choices with `decide`; ends early when a question is still to be
/// answered.
fn follow(
    s: &mut GameState,
    effect: &Effect,
    given_ctx: &ResolutionContext,
    mut decide: impl FnMut(&mut GameState) -> bool,
) -> ResolutionContext {
    let mut queue: VecDeque<Effect> = VecDeque::from([effect.clone()]);
    let mut ctx = given_ctx.clone();
    ctx.immediate = true;
    ctx.events_from
        .get_or_insert(s.history.this_turn.len() as u32);
    loop {
        let Some(e) = queue.pop_front() else {
            return ctx;
        };
        let progress = step(s, &e, &mut ctx, &mut queue);
        if stopped(s) {
            return ctx;
        }
        if let Progress::Pause { player, choice } = progress {
            match choose(s, ctx, queue, player, choice, &mut decide) {
                Some(next) => (ctx, queue) = next,
                None => return given_ctx.clone(),
            }
        }
    }
}

/// Rules 614.1a / 608.2d: follows a replacement effect's instructions in
/// place of an event of the action under way. A choice they ask is asked
/// before the event (`Decision::ReplacementEffectChoice`).
pub(crate) fn execute_replacement(
    s: &mut GameState,
    effect: &Effect,
    ctx: &ResolutionContext,
) -> ResolutionContext {
    replacement_instructions(s, effect, ctx, Shown::BeforeTheAction)
}

/// `execute_replacement` for the instructions that come after the event
/// ("instead puts that land onto the battlefield then sacrifices a land"):
/// a choice they ask is asked in the game as the event left it.
pub(crate) fn execute_after_event(
    s: &mut GameState,
    effect: &Effect,
    ctx: &ResolutionContext,
) -> ResolutionContext {
    replacement_instructions(s, effect, ctx, Shown::Now)
}

fn replacement_instructions(
    s: &mut GameState,
    effect: &Effect,
    ctx: &ResolutionContext,
    shown: Shown,
) -> ResolutionContext {
    let source = ctx.source;
    follow(s, effect, ctx, |s| {
        while let Some(Decision::EffectChoice { player, choice }) = s.pending.clone() {
            let question = Decision::ReplacementEffectChoice {
                player,
                source,
                choice,
            };
            let answered = ask(s, question, shown, |s, action| {
                crate::engine::answer_effect_choice(s, player, action.clone())
            });
            if answered.is_none() {
                return false;
            }
        }
        true
    })
}

/// Rule 728.4: the effect that restarted the game finishes resolving just
/// before the first turn's untap step, nobody getting priority.
pub(crate) fn finish_restart(s: &mut GameState) {
    if let Some(paused) = s.paused_resolution.take() {
        run(s, paused.remaining, paused.ctx, None);
    }
}
