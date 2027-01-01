//! Triggered abilities (rule 603).
//!
//! Rules implemented here:
//! - 603.1: a triggered ability is a trigger condition plus an effect
//!   (`TriggeredAbility`); 603.2 / 603.2a / 603.2c: it triggers once each
//!   time its event happens, whether or not spells could be cast.
//! - 603.2b: "at the beginning of" triggers (`fire`, as the step begins).
//! - 603.3: nothing happens when an ability triggers; it goes on the stack
//!   the next time a player would receive priority; 603.3a: controlled by
//!   whoever controlled the source when it triggered; 603.3b / 101.4 /
//!   405.3: in APNAP order. The engine never waits for a player to order their own
//!   simultaneous triggers: each player's go on the stack in the order they
//!   triggered, and the group is tagged with a shared
//!   `StackEntry::trigger_batch` so a client may offer to reorder it
//!   (`put_on_stack`, `clear_batch_markers`); 603.3c: a modal trigger's
//!   mode is chosen as it is put on the stack; 603.3d: targets are chosen
//!   as it is put on the stack, and it is removed if a required target has
//!   no legal choice.
//! - 603.4: an intervening "if" must hold to trigger and is checked again on
//!   resolution (608.2a).
//! - 603.6, 603.6a, 603.6c, 603.10, 603.10a: zone-change triggers; "enters"
//!   triggers see the new object and every permanent (including the
//!   newcomer) is checked; "dies" triggers look back at the object as it
//!   last existed (the `LastKnown` a `GameEvent::ZoneChange` from the
//!   battlefield carries), including the dying object's own "whenever this
//!   or another creature dies".
//! - 603.7, 603.7a-c: delayed triggered abilities created by effects
//!   (`queue_delayed`), which trigger once and keep referring to the objects
//!   they were created for.
//! - 603.2d: "triggers an additional time" statics, counted as the ability
//!   triggers (`doublers`, in the decide phase of `fire`), never for
//!   delayed or reflexive abilities; 603.2: each time an ability triggers is
//!   itself an event (`GameEvent::AbilityTriggered`, fired as it's queued,
//!   with its future stack id).
//! - 603.7b: delayed "whenever" abilities with a stated duration ("until
//!   your next turn", "this turn") trigger each time (`queue_delayed_trigger`);
//!   603.3d: a delayed ability's own targets are chosen as it's put on the
//!   stack.
//! - 603.12: reflexive triggered abilities ("when you do",
//!   `Effect::ReflexiveTrigger`, `queue_reflexive`).
//! - 603.2g: events are fired by the code that performs them, only once they
//!   happen, so a prevented or replaced event triggers nothing (prevented
//!   damage returns before `GameEvent::DamageDealt` fires).
//! - 113.6: abilities of cards in graveyards that say so trigger from there.
//! - 508.3a/d ("whenever [a creature] attacks", "whenever you attack"),
//!   601.2i (cast triggers), 702.108a (prowess), 119.9 (life-gain
//!   triggers), 121.1 (draw triggers), 702.21a (ward), 122.6 (counters put
//!   on), and combat-damage triggers: the events in `GameEvent`, matched
//!   against `Trigger::On` patterns in one place (`history::live_hits`).

use crate::ability::{Ability, ProposedEvent, SpellMode, StaticAbility, Trigger, TriggeredAbility};
use crate::card::CardDefinition;
use crate::effect::{Effect, ManaProduce};
use crate::engine::ask::decide;
use crate::engine::asker::Asker;
use crate::engine::history;
use crate::engine::resolve::condition_holds_with;
use crate::engine::targets;
use crate::error::InvalidAction;
use crate::event::{EventKind, EventPredicate, GameEvent, RandomChoice};
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaType;
use crate::name::Name;
use crate::object::{AbilityIdentity, AttackTarget, GameObject, times_listed};
use crate::stack::{StackEntry, StackSource, TargetedBy};
use crate::state::{
    CreatedBy, Decision, DelayedAt, DelayedTrigger, GameState, HeldAbility, HeldTrigger, Outcome,
    PendingTrigger, ResolutionContext, Roles, TriggersWhen,
};
use crate::target::{ObjectFilter, Predicate, SourceRelation, Target, TargetFilter, TargetSpec};
use crate::zone::Zone;

/// Rule 107.3e: a triggered ability whose X is another object's (the
/// cycling cost's) keeps that value in its targets' restrictions ("with
/// mana value X"), which otherwise read its source's X.
fn targets_with_x(specs: &[TargetSpec], x: u32) -> Vec<TargetSpec> {
    let mut specs = specs.to_vec();
    if x > 0 {
        for spec in &mut specs {
            if let TargetFilter::Object(filter) = &mut spec.filter {
                filter.fix_x(x);
            }
        }
    }
    specs
}

/// Rules 603.10a / 603.6c: a triggered ability's X as it triggers. One
/// that triggered on a permanent leaving the battlefield looks back: "the
/// number of [permanents]" counts those that were there right before the
/// first of those leaving at the same time did, itself included, by the
/// characteristics they had then.
fn amount_as_triggered(
    s: &GameState,
    amount: &crate::effect::Amount,
    controller: PlayerId,
    source: ObjectId,
    cause: Option<&GameEvent>,
) -> u32 {
    use crate::effect::{Aggregate, Amount, Objects};
    let n = if cause.is_some_and(GameEvent::left_battlefield)
        && let Amount::Aggregate {
            over: Objects::Matching(filter),
            what: Aggregate::Count,
        } = amount
        && filter.zone == crate::target::FilterZone::Battlefield
    {
        let matched = |id: ObjectId, card: &CardDefinition, player: PlayerId, token: bool| {
            targets::matches_characteristics_then(
                s,
                filter,
                card,
                player,
                token,
                id,
                Asker::new(controller, Some(source)),
            )
        };
        let left = history::departed_in_group(s)
            .into_iter()
            .filter(|(id, was)| matched(*id, &was.card, was.controller, was.token))
            .count();
        let stayed = s
            .permanents()
            .filter(|o| {
                history::as_before_departures(s, o.id)
                    .is_some_and(|card| matched(o.id, &card, o.controller, o.card.is_token))
            })
            .count();
        (left + stayed) as i32
    } else {
        s.evaluate_amount(amount, controller, Some(source))
    };
    n.max(0) as u32
}

/// The sources of a `RecipientDealtDamage` event that the trigger's
/// pattern accepts on their own (each tried as the only source), in the
/// order they dealt the damage.
fn damage_sources_matching(
    s: &GameState,
    trigger: &Trigger,
    event: &GameEvent,
    controller: PlayerId,
    source: ObjectId,
) -> Vec<ObjectId> {
    fn patterns(t: &Trigger) -> Vec<&crate::event::EventFilter> {
        match t {
            Trigger::On(f) => vec![f],
            Trigger::AnyOf(list) => list.iter().flat_map(patterns).collect(),
            Trigger::While { trigger, .. } | Trigger::During { trigger, .. } => patterns(trigger),
            _ => vec![],
        }
    }
    let GameEvent::RecipientDealtDamage { sources, .. } = event else {
        return vec![];
    };
    let filters: Vec<_> = patterns(trigger)
        .into_iter()
        .filter(|f| {
            f.kind == crate::event::EventKind::RecipientDealtDamage
                && f.when
                    .iter()
                    .any(|p| matches!(p, crate::event::EventPredicate::Source(_)))
        })
        .collect();
    sources
        .iter()
        .copied()
        .filter(|src| {
            let mut alone = event.clone();
            if let GameEvent::RecipientDealtDamage { sources, .. } = &mut alone {
                *sources = vec![*src];
            }
            filters.iter().any(|f| {
                !history::live_hits(s, f, &alone, Asker::new(controller, Some(source))).is_empty()
            })
        })
        .collect()
}

/// "At the beginning of the upkeep of enchanted creature's controller, ...
/// that creature" (rules 603.2b, 608.2k): the ability is about the permanent
/// the Aura enchants as the step begins, even if the Aura moves before it
/// resolves.
fn enchanted_as_step_began(
    s: &GameState,
    trigger: &Trigger,
    source: ObjectId,
    cause: Option<&GameEvent>,
) -> Option<Target> {
    let of_enchanted = |t: &Trigger| {
        matches!(t, Trigger::On(f) if f.when.iter().any(|p| {
            matches!(p, crate::event::EventPredicate::PlayerIs(crate::effect::PlayerRef::ControllerOfAttached))
        }))
    };
    if !matches!(cause, Some(GameEvent::StepBegan { .. })) || !any_event(trigger, &of_enchanted) {
        return None;
    }
    s.object(source)?.attached_to.map(Target::Object)
}

/// The kind and number of counters an event put on something (rule 122.6).
fn counters_put(event: Option<&GameEvent>) -> Option<(crate::object::CounterKind, u32)> {
    match event {
        Some(
            GameEvent::CountersPut { counter, count, .. }
            | GameEvent::PlayerCountersPut { counter, count, .. },
        ) => Some((counter.clone(), *count)),
        _ => None,
    }
}

/// Adds the counters of another event of the same group (rule 603.2c).
fn join_counters(
    all: &mut Vec<(crate::object::CounterKind, u32)>,
    more: Option<(crate::object::CounterKind, u32)>,
) {
    let Some((kind, n)) = more else {
        return;
    };
    match all.iter_mut().find(|(k, _)| *k == kind) {
        Some((_, m)) => *m += n,
        None => all.push((kind, n)),
    }
}

#[allow(clippy::too_many_arguments)]
fn queue(
    s: &mut GameState,
    card_name: &str,
    source: ObjectId,
    controller: PlayerId,
    t: &TriggeredAbility,
    index: Option<usize>,
    triggering: Option<Target>,
    triggering_player: Option<PlayerId>,
    event_amount: i32,
    related: Option<Target>,
    cause: Option<&GameEvent>,
    doubled_by: Vec<(ObjectId, u32)>,
) {
    let triggering = triggering.or_else(|| enchanted_as_step_began(s, &t.trigger, source, cause));
    // Which of the source's abilities it is, whatever else it gains or
    // loses. Rule 603.10a: one of a permanent that left the battlefield,
    // looking back, is one of those it last had (`last_known`).
    let on_battlefield = s.object(source).is_some_and(|o| o.is_on_battlefield());
    let departed =
        t.functions_in.is_battlefield() && !on_battlefield && s.last_known.contains_key(&source);
    // Its index is then the one it had before the first of them left.
    let looks_back = departed
        || on_battlefield
            && cause.is_some_and(|e| e.left_battlefield())
            && t.trigger.is_leaves_the_battlefield();
    let identity = index.map(|i| {
        let before = || {
            let before = history::triggers_before_departures(s, source);
            before.into_iter().find(|(_, at, _)| *at == i)
        };
        if looks_back && let Some((.., was)) = before() {
            was
        } else if departed {
            AbilityIdentity::Index(i)
        } else {
            s.ability_identity(source, i)
        }
    });
    // How often it's among those of its source this list names.
    let listed = |s: &GameState, list: fn(&GameObject) -> &Vec<AbilityIdentity>| {
        identity.as_ref().zip(index).map_or(0, |(identity, i)| {
            s.noted_on(source)
                .map_or(0, |o| times_listed(list(o), identity, i))
        })
    };
    // How many more times it may trigger, if its text limits it ("triggers
    // only once each turn", "triggers only once"), whatever makes it trigger
    // additional times (603.2d).
    let room = |s: &GameState| {
        let turn = (t.limit_each_turn())
            .map(|n| (n as usize).saturating_sub(listed(s, |o| &o.triggers_fired_this_turn)));
        let ever =
            (t.once_ever).then(|| 1usize.saturating_sub(listed(s, |o| &o.triggers_fired_ever)));
        turn.into_iter().chain(ever).min()
    };
    // Rule 603.2c: "whenever one or more ...": once for events that happen
    // at the same time; the objects matched by the others join the one
    // waiting to go on the stack ("that many", "one of them").
    let group = triggers_as_group(&t.trigger, cause).then_some(s.history.group);
    // Rule 603.2c: "whenever one or more [kind] counters are put on
    // [permanents] ..., put that many": the counters, across the group's
    // events, rather than the permanents.
    let counts_counters = group.is_some() && matches!(cause, Some(GameEvent::CountersPut { .. }));
    // Rule 706: "whenever you roll one or more dice": the highest result
    // among them ("if any of those results was 10 or higher").
    let highest_roll = group.is_some() && matches!(cause, Some(GameEvent::DieRolled { .. }));
    let (triggering, mut group_objects, mut event_amount) = match (group, triggering) {
        (Some(_), Some(Target::Object(o))) if counts_counters => (None, vec![o], event_amount),
        (Some(_), Some(Target::Object(o))) => (None, vec![o], 1),
        (_, triggering) => (triggering, vec![], event_amount),
    };
    // Rules 510.2 / 603.2c: "whenever one or more [sources] deal damage to
    // [a recipient]": "those [sources]" are the ones that dealt it the
    // damage and match the pattern.
    if group.is_none()
        && let Some(event @ GameEvent::RecipientDealtDamage { .. }) = cause
    {
        group_objects = damage_sources_matching(s, &t.trigger, event, controller, source);
    }
    // Rules 603.4 / 603.2c: the intervening "if" of a "whenever one or
    // more ..." ability is about the whole group of simultaneous events
    // ("if none of them were cast"), so it's judged again as each event of
    // the group joins: the ability is waiting to go on the stack only while
    // it holds for all of them so far. (One removed this way stays recorded
    // as having triggered, `GameEvent::AbilityTriggered`.)
    let group_condition = match (&t.condition, group) {
        (Some(c), Some(_)) => {
            let asker = Asker::new(controller, Some(source));
            for f in one_or_more_filters(&t.trigger) {
                for o in history::group_hits(s, f, asker) {
                    if !group_objects.contains(&o) {
                        group_objects.push(o);
                    }
                }
            }
            if !group_objects.is_empty() && !counts_counters {
                event_amount = group_objects.len() as i32;
            }
            let mut ctx = ResolutionContext::new(controller, source);
            ctx.kicked = s.object(source).map_or(0, |o| o.kickers_paid());
            ctx.targets = vec![None; t.targets.len()];
            ctx.roles.player = triggering_player;
            ctx.call(Name::GROUP, Outcome::of(group_objects.clone()));
            ctx.last_moved = group_objects.clone();
            ctx.event_amount = event_amount;
            Some(condition_holds_with(s, c, &ctx))
        }
        _ => None,
    };
    if group_condition == Some(false) {
        let waiting = s.pending_triggers.len();
        s.pending_triggers.retain(|p| {
            !(p.source == source && p.ability_identity == identity && p.group == group)
        });
        let removed = waiting - s.pending_triggers.len();
        if t.limit_each_turn().is_some()
            && let Some(identity) = &identity
            && let Some(obj) = crate::engine::resolve::source_to_note_on(s, source)
        {
            let fired = &mut obj.triggers_fired_this_turn;
            for _ in 0..removed {
                if let Some(last) = fired.iter().rposition(|f| f == identity) {
                    fired.remove(last);
                }
            }
        }
        return;
    }
    // Rule 603.2c: "whenever one or more ... on a permanent or player":
    // once for each object or player among simultaneous events; another
    // event about the same one adds its amount to the ability waiting to
    // go on the stack (to each instance, if it triggered more than once).
    let each = is_one_or_more_on_each(&t.trigger).then_some(s.history.group);
    if each.is_some() {
        let mut waiting = vec![];
        for (i, p) in s.pending_triggers.iter_mut().enumerate().filter(|(_, p)| {
            p.source == source
                && p.ability_identity == identity
                && p.group == each
                && p.triggering == triggering
                && p.triggering_player == triggering_player
        }) {
            waiting.push(i);
            join_counters(&mut p.event_counters, counters_put(cause));
            p.event_amount += event_amount;
        }
        if !waiting.is_empty() {
            let more = join_doublers(s, &waiting, &doubled_by, room(s), card_name, cause);
            note_triggered(s, source, identity.as_ref(), t, more);
            return;
        }
    }
    if group.is_some() {
        let mut waiting = vec![];
        for (i, p) in s.pending_triggers.iter_mut().enumerate().filter(|(_, p)| {
            p.source == source && p.ability_identity == identity && p.group == group
        }) {
            waiting.push(i);
            join_counters(&mut p.event_counters, counters_put(cause));
            if counts_counters {
                p.event_amount += event_amount;
            }
            if highest_roll {
                p.event_amount = p.event_amount.max(event_amount);
            }
            for o in &group_objects {
                if !p.group_objects.contains(o) {
                    p.group_objects.push(*o);
                    if !counts_counters {
                        p.event_amount = p.group_objects.len() as i32;
                    }
                }
            }
        }
        if !waiting.is_empty() {
            let more = join_doublers(s, &waiting, &doubled_by, room(s), card_name, cause);
            note_triggered(s, source, identity.as_ref(), t, more);
            return;
        }
    }
    // Rule 603.2: "this ability triggers only once [twice] each turn", and
    // "this ability triggers only once": for this object (a new one may
    // trigger it again, 400.7); recorded once it triggers.
    let room = room(s);
    if room == Some(0) {
        return;
    }
    // Rule 603.2h: "do this only once each turn": not if it was done.
    // (A game saved before `done_once_this_turn` has it with the others.)
    if t.do_only_once_each_turn
        && (listed(s, |o| &o.done_once_this_turn) > 0
            || listed(s, |o| &o.triggers_fired_this_turn) > 0)
    {
        return;
    }
    let kicked = s.object(source).map_or(0, |o| o.kickers_paid());
    // Rule 603.4: an intervening "if" must be true for the ability to
    // trigger at all, and is checked again as it resolves.
    let wrap = |effect: &Effect| match &t.condition {
        Some(c) => Effect::when(c.clone(), effect.clone()),
        None => effect.clone(),
    };
    // Rule 603.2: the event's other object or player
    // (`Objects::TriggeringOther`).
    let triggering_related = match group {
        None => related.or_else(|| cause.and_then(|e| e.related(triggering))),
        Some(_) => None,
    };
    // Rule 107.3m: a permanent's own enters-the-battlefield ability that
    // refers to X uses the X of the spell it was.
    let x = match (&t.trigger, triggering, cause) {
        (Trigger::On(f), Some(Target::Object(entered)), _)
            if f.kind == EventKind::Entered && entered == source =>
        {
            s.object(source).map_or(0, |o| o.x)
        }
        // Rule 702.168e: "when this is turned face up" uses the X chosen
        // as the disguise special action was taken.
        (Trigger::On(f), Some(Target::Object(turned)), _)
            if f.kind == EventKind::TurnedFaceUp && turned == source =>
        {
            s.object(source).map_or(0, |o| o.x)
        }
        // Rules 702.29c / 107.3e: "when you cycle this card" uses the X
        // paid for the cycling cost.
        (Trigger::CycleThis, _, Some(GameEvent::Cycled { x, .. })) => *x,
        // Rules 603.3d / 603.10a: "where X is [amount]", as it triggers.
        _ => t.x_is.as_ref().map_or(0, |amount| {
            amount_as_triggered(s, amount, controller, source, cause)
        }),
    };
    if let Some(c) = &t.condition
        && group_condition.is_none()
    {
        let mut ctx = ResolutionContext::new(controller, source);
        ctx.kicked = kicked;
        ctx.targets = vec![None; t.targets.len()];
        ctx.roles = Roles {
            object: triggering,
            player: triggering_player,
            other: triggering_related,
        };
        ctx.event_amount = event_amount;
        ctx.paid_for_cost = paid_to_cast(s, source);
        // Rule 603.4: "if X is 5 or more" (702.156a).
        ctx.x = x;
        if !condition_holds_with(s, c, &ctx) {
            return;
        }
    }
    // Rule 603.4: an ability whose intervening "if" was false didn't
    // trigger, so only now has it triggered once (ever, or this turn).
    // Rule 603.2d: with "triggers an additional time" abilities, that many
    // more times, as far as its own limit lets it.
    let additional = room.map_or(doubled_by.len(), |n| doubled_by.len().min(n - 1));
    note_triggered(s, source, identity.as_ref(), t, additional + 1);
    let modes: Vec<SpellMode> = t
        .modes
        .iter()
        .map(|m| SpellMode {
            effect: wrap(&m.effect),
            ..m.clone()
        })
        .collect();
    s.log(match &t.text {
        Some(text) => msg!(
            "log-triggers-text",
            card = crate::mechanics::face_down::name_arg(card_name),
            text = Arg::card_text(text.clone())
        ),
        None => msg!(
            "log-triggers",
            card = crate::mechanics::face_down::name_arg(card_name)
        ),
    });
    // Rules 603.3d / 601.2c: another player named by the ability chooses
    // its targets.
    let target_chooser = t.targets_chosen_by.and_then(|r| {
        let mut ctx = ResolutionContext::new(controller, source);
        ctx.targets = vec![None; t.targets.len()];
        ctx.roles = Roles {
            object: triggering,
            player: triggering_player,
            other: triggering_related,
        };
        crate::engine::resolve::players(s, &ctx, r).first().copied()
    });
    // Rule 400.7e: what the permanent became is found only in a public zone;
    // elsewhere, "it" is the permanent, as it last existed.
    let triggering = triggering.map(|t| match t {
        Target::Object(id)
            if s.object(id)
                .is_some_and(|o| matches!(o.zone, Zone::Library(_) | Zone::Hand(_))) =>
        {
            Target::Object(s.last_known.get(&id).map_or(id, |was| was.id))
        }
        _ => t,
    });
    // Rules 603.10a / 400.7e: an ability looking back from a permanent that
    // left together with what it triggered on isn't about its own move, so
    // "this" stays the permanent it was.
    let source_found = s
        .last_known
        .get(&source)
        .filter(|was| {
            was.is_on_battlefield()
                && was.id != source
                && t.functions_in
                    .covers(crate::ability::FunctionsIn::Battlefield)
                && cause.is_some_and(|e| !e.objects().contains(&source))
        })
        .map(|was| was.id);
    s.pending_triggers.push(PendingTrigger {
        source_found,
        granted_by: t.granted_by,
        target_chooser,
        source_transformations: None,
        controller,
        source,
        source_name: card_name.to_string(),
        targets: targets_with_x(&t.targets, x),
        effect: wrap(&t.effect),
        triggering,
        triggering_player,
        triggering_related,
        triggering_targets: recorded_targets(s, triggering),
        event_amount,
        // Rules 603.2 / 702.24a: the mana the event spent.
        event_mana: cause.map(|e| e.mana_spent().to_vec()).unwrap_or_default(),
        event_counters: counters_put(cause).into_iter().collect(),
        votes: match cause {
            Some(GameEvent::PlayersFinishedVoting { votes }) => votes.clone(),
            _ => vec![],
        },
        // Rule 120.10: "the excess" of the damage it triggered on.
        event_excess: match cause {
            Some(
                GameEvent::DamageDealt { excess_amount, .. }
                | GameEvent::RecipientDealtDamage { excess_amount, .. },
            ) => *excess_amount,
            _ => 0,
        },
        preset_targets: vec![],
        outer_roles: Roles::default(),
        ability_index: index,
        ability_identity: identity,
        modes,
        modes_once: t.modes_once,
        modes_choose: t.choose,
        modes_up_to: t.choose_up_to,
        modes_min: t.choose_min.unwrap_or(0),
        modes_once_each_turn: t.modes_once_each_turn,
        modes_at_random: t.modes_at_random,
        modes_choose_amount: t.choose_amount.clone(),
        modes_chosen: vec![],
        text: t.text.clone(),
        created_by: None,
        batch: None,
        x,
        group: group.or(each),
        group_objects,
        doubled_by,
        ability_id: None,
        backup: t.backup,
    });
    // Rule 603.2d: it triggers that many more times.
    let first = s.pending_triggers.len() - 1;
    for _ in 0..additional {
        trigger_again(s, first, card_name);
    }
    announce_triggers(s, first, cause);
}

/// Rule 603.2d: the ability waiting at `i` triggers an additional time.
fn trigger_again(s: &mut GameState, i: usize, card_name: &str) {
    s.log(msg!(
        "log-triggers-additional",
        card = crate::mechanics::face_down::name_arg(card_name)
    ));
    let again = s.pending_triggers[i].clone();
    s.pending_triggers.push(again);
}

/// Rule 603.2: each time an ability triggers is an event, which abilities
/// ("whenever a triggered ability of [...] triggers") may trigger on: the
/// waiting abilities from `first` on.
fn announce_triggers(s: &mut GameState, first: usize, cause: Option<&GameEvent>) {
    let cause_kind = cause.map(GameEvent::kind);
    for i in first..s.pending_triggers.len() {
        let ability = s.new_stack_ability_id();
        let p = &mut s.pending_triggers[i];
        p.ability_id = Some(ability);
        let (source, player) = (p.source, p.controller);
        let (index, numeral) = (p.ability_index, p.event_amount);
        let final_chapter = crate::mechanics::saga::is_final_chapter(s, source, index, numeral);
        fire(
            s,
            GameEvent::AbilityTriggered {
                ability,
                source,
                player,
                cause: cause_kind,
                cause_about_source: cause.is_some_and(|e| e.is_about(source)),
                final_chapter,
            },
        );
    }
}

/// Rules 603.2c-d: an event joining the "one or more" abilities waiting
/// at `waiting` may be the one an "it triggers an additional time" ability
/// names: each of those (`doubled_by`) that hadn't applied yet does now.
/// `room`: how many more times it may trigger, if that's limited. Returns
/// how many more times it did.
fn join_doublers(
    s: &mut GameState,
    waiting: &[usize],
    doubled_by: &[(ObjectId, u32)],
    room: Option<usize>,
    card_name: &str,
    cause: Option<&GameEvent>,
) -> usize {
    let Some(first) = waiting.first().copied() else {
        return 0;
    };
    let new: Vec<(ObjectId, u32)> = doubled_by
        .iter()
        .filter(|d| !s.pending_triggers[first].doubled_by.contains(d))
        .copied()
        .collect();
    if new.is_empty() {
        return 0;
    }
    for i in waiting {
        s.pending_triggers[*i].doubled_by.extend(&new);
    }
    let from = s.pending_triggers.len();
    let more = room.map_or(new.len(), |n| new.len().min(n));
    for _ in 0..more {
        trigger_again(s, first, card_name);
    }
    announce_triggers(s, from, cause);
    more
}

/// Records that the ability `t` of `source` triggered `times` times, if its
/// text limits how often it may.
fn note_triggered(
    s: &mut GameState,
    source: ObjectId,
    identity: Option<&AbilityIdentity>,
    t: &TriggeredAbility,
    times: usize,
) {
    if (t.once_ever || t.limit_each_turn().is_some())
        && let Some(identity) = identity
        && let Some(obj) = crate::engine::resolve::source_to_note_on(s, source)
    {
        let noted = std::iter::repeat_n(identity, times).cloned();
        if t.once_ever {
            obj.triggers_fired_ever.extend(noted.clone());
        }
        if t.limit_each_turn().is_some() {
            obj.triggers_fired_this_turn.extend(noted);
        }
    }
}

/// Rule 603.2c: a "whenever one or more ..." trigger (possibly with a
/// condition or a step that's part of its trigger event), which triggers
/// once for simultaneous events.
fn is_one_or_more(trigger: &Trigger) -> bool {
    match trigger {
        Trigger::OneOrMore(_) => true,
        Trigger::While { trigger, .. } | Trigger::During { trigger, .. } => is_one_or_more(trigger),
        Trigger::AnyOf(list) => !list.is_empty() && list.iter().all(is_one_or_more),
        _ => false,
    }
}

/// Whether what `cause` triggers is a "whenever one or more ..." ability: of
/// "whenever a player discards a card or mills one or more cards", only the
/// milling.
fn triggers_as_group(trigger: &Trigger, cause: Option<&GameEvent>) -> bool {
    is_one_or_more(trigger)
        || match trigger {
            Trigger::AnyOf(list) => list.iter().any(|t| {
                is_one_or_more(t)
                    && one_or_more_filters(t)
                        .iter()
                        .any(|f| cause.is_some_and(|e| e.kind() == f.kind))
            }),
            _ => false,
        }
}

/// Rule 603.2c: a "whenever one or more ... on a permanent or player"
/// trigger (possibly with a condition or a step that's part of its trigger
/// event), which triggers once for each object or player among
/// simultaneous events.
fn is_one_or_more_on_each(trigger: &Trigger) -> bool {
    match trigger {
        Trigger::OneOrMoreOnEach(_) => true,
        Trigger::While { trigger, .. } | Trigger::During { trigger, .. } => {
            is_one_or_more_on_each(trigger)
        }
        _ => false,
    }
}

/// The event patterns of a "whenever one or more ..." trigger.
fn one_or_more_filters(trigger: &Trigger) -> Vec<&crate::event::EventFilter> {
    match trigger {
        Trigger::OneOrMore(f) => vec![f],
        Trigger::While { trigger, .. } | Trigger::During { trigger, .. } => {
            one_or_more_filters(trigger)
        }
        Trigger::AnyOf(list) => list.iter().flat_map(one_or_more_filters).collect(),
        _ => vec![],
    }
}

/// Rule 603.2d: the abilities that make a triggered ability of `source`
/// trigger an additional time, because of `cause` (the permanent each is on
/// and its place there), one time each: the "triggers an additional time"
/// static abilities that apply (`StaticAbility::TriggersAdditionalTime`).
/// `last_known`: the source as it last existed, if it has left the
/// battlefield (rule 603.10a: its leaves-the-battlefield abilities look
/// back in time).
fn doublers(
    s: &GameState,
    source: ObjectId,
    cause: Option<&GameEvent>,
    last_known: Option<&crate::event::LastKnown>,
) -> Vec<(ObjectId, u32)> {
    let _layers = s.layer_session();
    // Rule 603.10a: when the cause is a permanent leaving the battlefield,
    // the game looks back in time: the permanents that left in the same
    // group of simultaneous events (this event's among them) still apply
    // their "triggers an additional time" abilities, and a source among
    // them is judged as it last existed.
    let departed: Vec<(ObjectId, std::sync::Arc<crate::event::LastKnown>)> = match cause {
        Some(e) if e.left_battlefield() => {
            let this_one = e.objects().first().copied();
            let own = match e {
                GameEvent::ZoneChange {
                    last_known: Some(lk),
                    ..
                }
                | GameEvent::Sacrificed { last_known: lk, .. }
                | GameEvent::Destroyed { last_known: lk, .. } => Some(lk.clone()),
                _ => None,
            };
            this_one
                .zip(own)
                .into_iter()
                .chain(history::departed_with(s, this_one))
                .collect()
        }
        _ => vec![],
    };
    let source_was = last_known.or_else(|| {
        s.object(source)
            .is_none_or(|o| !o.is_on_battlefield())
            .then(|| {
                departed
                    .iter()
                    .find(|(id, _)| *id == source)
                    .map(|(_, lk)| &**lk)
            })
            .flatten()
    });
    let mut n = vec![];
    let mut count = |abilities: &[Ability],
                     src: ObjectId,
                     src_controller: PlayerId,
                     kicked: bool| {
        for (i, ability) in abilities.iter().enumerate() {
            let (st, condition) = match ability {
                Ability::Static(StaticAbility::Conditional { condition, ability }) => {
                    (&**ability, Some(condition))
                }
                Ability::Static(st) => (st, None),
                _ => continue,
            };
            let StaticAbility::TriggersAdditionalTime {
                sources,
                cause: wanted,
            } = st
            else {
                continue;
            };
            // "If [an event] causes ...".
            if let Some(wanted) = wanted
                && !cause.is_some_and(|e| caused_by(s, wanted, e, src_controller, src))
            {
                continue;
            }
            let matches = match source_was {
                Some(lk) => targets::matches_last_known(
                    s,
                    sources,
                    &lk.card,
                    lk.controller,
                    lk.token,
                    source,
                    Asker::new(src_controller, Some(src)),
                ),
                None => targets::object_matches(
                    s,
                    sources,
                    source,
                    Asker::new(src_controller, Some(src)),
                ),
            };
            if matches
                && condition.is_none_or(|c| {
                    crate::engine::resolve::condition_holds(s, c, src_controller, Some(src), kicked)
                })
            {
                n.push((src, i as u32));
            }
        }
    };
    for src in s.static_sources() {
        let Some(chars) = s.characteristics_arc(src.id) else {
            continue;
        };
        if src.is_card_in_command_zone() {
            // Rule 113.6b: only those that say they work there.
            let here: Vec<Ability> = chars
                .abilities
                .iter()
                .filter(|a| a.works_in_command_zone())
                .cloned()
                .collect();
            count(&here, src.id, src.controller, src.kicked);
            continue;
        }
        count(&chars.abilities, src.id, src.controller, src.kicked);
    }
    for (id, lk) in &departed {
        count(&lk.card.abilities, *id, lk.controller, false);
    }
    // Rule 603.10a: an object that left the battlefield looks back in time:
    // its own "triggers an additional time" abilities (printed or granted,
    // as it last existed) apply to its own leaves-the-battlefield abilities.
    if let Some(lk) = last_known
        && !departed.iter().any(|(id, _)| *id == source)
    {
        count(&lk.card.abilities, source, lk.controller, false);
    }
    n
}

/// Rule 603.2d: whether `event` is the kind of event `wanted` names as the
/// cause ("if a permanent entering the battlefield causes ..."), judged for
/// the static ability's controller and source. A permanent put onto the
/// battlefield enters it (603.6a): the zone change that put it there
/// matches an "enters" cause as its entering does.
fn caused_by(
    s: &GameState,
    wanted: &crate::event::EventFilter,
    event: &GameEvent,
    controller: PlayerId,
    source: ObjectId,
) -> bool {
    let asker = Asker::new(controller, Some(source));
    if !history::live_hits(s, wanted, event, asker).is_empty() {
        return true;
    }
    match (wanted.kind, event) {
        (
            EventKind::Entered,
            GameEvent::ZoneChange {
                object,
                from,
                to: Zone::Battlefield,
                ..
            },
        ) => {
            let entered = GameEvent::Entered {
                object: *object,
                from: Some(*from),
                put_by: s.object(*object).and_then(|o| o.put_by),
                face_down: s.object(*object).is_some_and(|o| o.face_down),
                as_entered: None,
                controller: s.object(*object).map(|o| o.controller),
            };
            !history::live_hits(s, wanted, &entered, asker).is_empty()
        }
        // Rules 510.2 / 120.4d: all a source dealt, a recipient was dealt or
        // a combat damage step dealt at once is that damage: each part of
        // it is a cause.
        (
            EventKind::DamageDealt,
            GameEvent::SourceDealtDamage { .. }
            | GameEvent::RecipientDealtDamage { .. }
            | GameEvent::PlayersDealtCombatDamage { .. },
        ) => history::this_group(s).iter().any(|e| {
            let GameEvent::DamageDealt {
                source: from,
                player,
                object,
                combat,
                ..
            } = e
            else {
                return false;
            };
            let part_of_it = match event {
                GameEvent::SourceDealtDamage { source, .. } => source == from,
                GameEvent::RecipientDealtDamage {
                    player: p,
                    object: o,
                    ..
                } => p == player && o == object,
                _ => *combat && player.is_some(),
            };
            part_of_it && !history::live_hits(s, wanted, e, asker).is_empty()
        }),
        _ => false,
    }
}

/// Rule 603.7: delayed triggered abilities whose moment has come.
pub(crate) fn queue_delayed(s: &mut GameState, at: DelayedAt) {
    let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut s.delayed_triggers)
        .into_iter()
        .partition(|d| d.at == at);
    s.delayed_triggers = later;
    for d in now {
        queue_delayed_trigger(s, d, NO_RIDERS);
    }
}

/// Rule 603.7: delayed triggered abilities matching `now` trigger.
pub(crate) fn queue_delayed_where(s: &mut GameState, now: impl Fn(&DelayedTrigger) -> bool) {
    let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut s.delayed_triggers)
        .into_iter()
        .partition(|d| now(d));
    s.delayed_triggers = later;
    for d in now {
        queue_delayed_trigger(s, d, NO_RIDERS);
    }
}

/// Rules 603.10a / 115.7: when the triggering object is a spell or ability
/// on the stack ("whenever you cast a spell that targets ..."), the objects
/// it targets now, as the ability triggers; the ability refers to these
/// even if the spell's targets later change or it leaves the stack.
fn recorded_targets(
    s: &GameState,
    triggering: Option<Target>,
) -> Option<crate::stack::RecordedTargets> {
    let Some(Target::Object(of)) = triggering else {
        return None;
    };
    let entry = s
        .stack
        .iter()
        .find(|e| e.source == StackSource::Spell(of) || e.ability_id == Some(of))?;
    Some(crate::stack::RecordedTargets {
        of,
        targets: entry
            .targets
            .iter()
            .filter_map(|t| match t {
                Target::Object(id) => Some(*id),
                _ => None,
            })
            .collect(),
    })
}

/// What a trigger event hands a delayed triggered ability ("the next time you
/// cast a spell, copy that spell"): the object, the player and the related
/// object (rule 603.2), and the event's amount.
type Riders = (Option<Target>, Option<PlayerId>, i32, Option<Target>);

const NO_RIDERS: Riders = (None, None, 0, None);

/// A delayed triggered ability triggers (rule 603.7): it waits to be put on
/// the stack, with the objects and players it was created about, then what
/// its trigger event was about.
fn queue_delayed_trigger(s: &mut GameState, d: DelayedTrigger, riders: Riders) {
    let (triggering, triggering_player, event_amount, triggering_related) = riders;
    s.log(msg!(
        "log-delayed-triggers",
        source = crate::mechanics::face_down::name_arg(&d.source_name)
    ));
    s.pending_triggers.push(PendingTrigger {
        doubled_by: vec![],
        source_found: d.source_found,
        granted_by: None,
        target_chooser: None,
        source_transformations: d.source_transformations,
        text: None,
        created_by: d.origin.map(|origin| {
            Box::new(CreatedBy {
                origin,
                when: TriggersWhen::Delayed(d.at),
            })
        }),
        controller: d.controller,
        source: d.source,
        source_name: d.source_name,
        // Rule 603.3d: its own targets, chosen as it's put on the stack.
        targets: d.target_specs,
        effect: d.effect,
        triggering,
        triggering_player,
        triggering_related,
        triggering_targets: recorded_targets(s, triggering),
        event_amount,
        event_excess: 0,
        event_mana: vec![],
        votes: vec![],
        event_counters: vec![],
        preset_targets: d.targets,
        outer_roles: d.outer_roles,
        ability_index: None,
        ability_identity: None,
        modes: vec![],
        modes_once: false,
        modes_choose: 0,
        modes_up_to: false,
        modes_min: 0,
        modes_once_each_turn: false,
        modes_at_random: false,
        modes_choose_amount: None,
        modes_chosen: vec![],
        batch: None,
        // Rule 107.3n: X is the creating spell's or ability's X.
        x: d.x,
        group: None,
        group_objects: vec![],
        ability_id: None,
        backup: false,
    });
}

/// A triggered ability with no source (rules 702.179d, 727.2, 729.1:
/// `mechanics::inherent_triggers`) triggered on `cause`. It
/// waits to be put on the stack like any of that player's triggers; its
/// source is `ObjectId::NONE`, so nothing finds a source for it. Its
/// triggering is an event (603.2) like any ability's.
fn queue_sourceless(
    s: &mut GameState,
    ability: crate::mechanics::InherentTrigger,
    cause: &GameEvent,
) {
    let crate::mechanics::InherentTrigger {
        controller,
        name,
        text,
        effect,
        object,
        player,
    } = ability;
    s.log(msg!(
        "log-player-ability-triggers",
        ability = Arg::name(name),
        player = s.player_arg(controller)
    ));
    let ability = s.new_stack_ability_id();
    s.pending_triggers.push(PendingTrigger {
        doubled_by: vec![],
        source_found: None,
        granted_by: None,
        target_chooser: None,
        source_transformations: None,
        text: Some(text.to_string()),
        created_by: None,
        controller,
        source: ObjectId::NONE,
        source_name: name.to_string(),
        targets: vec![],
        effect,
        triggering: object,
        triggering_player: player,
        triggering_related: None,
        triggering_targets: None,
        event_amount: 0,
        event_excess: 0,
        event_mana: vec![],
        votes: vec![],
        event_counters: vec![],
        preset_targets: vec![],
        outer_roles: Roles::default(),
        ability_index: None,
        ability_identity: None,
        modes: vec![],
        modes_once: false,
        modes_choose: 0,
        modes_up_to: false,
        modes_min: 0,
        modes_once_each_turn: false,
        modes_at_random: false,
        modes_choose_amount: None,
        modes_chosen: vec![],
        batch: None,
        x: 0,
        group: None,
        group_objects: vec![],
        ability_id: Some(ability),
        backup: false,
    });
    fire(
        s,
        GameEvent::AbilityTriggered {
            ability,
            source: ObjectId::NONE,
            player: controller,
            cause: Some(cause.kind()),
            cause_about_source: false,
            final_chapter: false,
        },
    );
}

/// Rule 603.12: a resolving spell or ability creates a reflexive triggered
/// ability ("when you do"), which triggers at once. Like a delayed trigger
/// (603.7d-e), its source is the spell or the source of the ability that
/// created it, and it is controlled by whoever controlled that as it resolved;
/// it remembers the X paid. Like a delayed trigger's (603.7c), its effect
/// refers to the objects of the resolution that created it: that spell's or
/// ability's targets follow its own ("that creature deals damage"), what its
/// event was about stands for whatever its own names nothing for, and the
/// objects the previous instruction moved or created are its
/// `Objects::LastMoved` ("create a token ... When you do, attach it"). Rules
/// 603.12 / 603.3d: a reflexive ability of a triggered ability keeps the
/// player its parent triggered on ("that player"), so its own targets can be
/// restricted to what that player controls or owns
/// (`ControllerFilter::TriggeringPlayer`), chosen as it's put on the stack.
pub(crate) fn queue_reflexive(
    s: &mut GameState,
    ctx: &ResolutionContext,
    targets: Vec<TargetSpec>,
    effect: Effect,
) {
    let preset_targets = ctx
        .targets
        .iter()
        .map(|t| t.unwrap_or(Target::Object(ObjectId(u32::MAX))))
        .collect();
    // The parent's triggering player, for "that player".
    let triggering_player = ctx.triggering_player();
    // Rule 603.12: it refers to what the parent did: the objects it moved
    // or created ("those cards") and the permanent it sacrificed ("that
    // creature", as it last existed, 608.2h).
    let mut prefix = vec![];
    if ctx.that_player.is_some() {
        prefix.push(Effect::BindPlayer(ctx.that_player));
    }
    if !ctx.known.is_empty() {
        prefix.push(Effect::Known(ctx.known.clone()));
    }
    if !ctx.last_moved.is_empty() {
        prefix.push(Effect::LastMovedAre(ctx.last_moved.clone()));
    }
    if let Some(id) = ctx.last_sacrificed {
        prefix.push(Effect::LastSacrificedIs(id));
    }
    let effect = if prefix.is_empty() {
        effect
    } else {
        prefix.push(effect);
        Effect::Sequence(prefix)
    };
    // Rules 603.12 / 608.2h: "when you do, ... target [card] with mana
    // value X": the X paid as the parent resolved.
    // "Up to that many target creatures": the number is what the parent did,
    // since the reflexive ability has no count of its own (601.2c).
    let targets: Vec<TargetSpec> = ctx.capture(s, &targets);
    let source_name = s.name_of(ctx.source);
    s.log(msg!(
        "log-reflexive-triggers",
        source = crate::mechanics::face_down::name_arg(&source_name)
    ));
    s.pending_triggers.push(PendingTrigger {
        doubled_by: vec![],
        source_found: this_when_created(s, ctx),
        granted_by: None,
        target_chooser: None,
        source_transformations: None,
        text: None,
        created_by: Some(Box::new(CreatedBy {
            origin: s.origin_in(ctx),
            when: TriggersWhen::Reflexive,
        })),
        controller: ctx.controller,
        source: ctx.source,
        source_name,
        targets,
        effect,
        triggering: None,
        triggering_player,
        triggering_related: None,
        triggering_targets: None,
        event_amount: ctx.event_amount,
        event_excess: ctx.event_excess,
        event_mana: ctx.event_mana.clone(),
        votes: ctx.votes.clone(),
        event_counters: ctx.event_counters.clone(),
        preset_targets,
        outer_roles: ctx.roles,
        ability_index: None,
        ability_identity: None,
        modes: vec![],
        modes_once: false,
        modes_choose: 0,
        modes_up_to: false,
        modes_min: 0,
        modes_once_each_turn: false,
        modes_at_random: false,
        modes_choose_amount: None,
        modes_chosen: vec![],
        batch: None,
        x: ctx.x,
        group: None,
        group_objects: vec![],
        ability_id: None,
        backup: false,
    });
}

/// What a triggered ability is about: the triggering object, the triggering
/// player, `Amount::EventAmount`, and the other object the event was about
/// where only the match tells which (each pair of an event about many blocks);
/// else `GameEvent::related` does.
type Ride = Riders;

/// `rides` for an event that matched `filter`: "that player" of "whenever a
/// player puts [it] onto the battlefield" is who put it (rule 608.2c).
fn rides_of(filter: &crate::event::EventFilter, event: &GameEvent, hit: Option<ObjectId>) -> Ride {
    let (object, player, amount, related) = rides(event, hit);
    let put_by = match event {
        GameEvent::Entered { put_by, .. }
            if filter
                .when
                .iter()
                .any(|p| matches!(p, crate::event::EventPredicate::PutBy(_))) =>
        {
            *put_by
        }
        _ => None,
    };
    (object, put_by.or(player), amount, related)
}

/// What a `Trigger::On` ability sees of the event it triggered on (see
/// `GameEvent`), `hit` being the object the pattern matched, if it asks
/// about one.
/// Rules 603.2c / 510.2: for "one or more [sources] deal damage to a
/// [permanent or player]", the trigger is about what was dealt the damage,
/// whichever source dealt it: that object, or that player and no object.
fn recipient_ride(event: &GameEvent, ride: Ride) -> Ride {
    let (object, player, amount, related) = ride;
    let object = match event {
        GameEvent::DamageDealt { object, .. } => object.map(Target::Object),
        _ => object,
    };
    (object, player, amount, related)
}

fn rides(event: &GameEvent, hit: Option<ObjectId>) -> Ride {
    use GameEvent as E;
    let object = match event {
        E::Attacked { .. } | E::Unblocked { .. } | E::Blocks { .. } => hit,
        // The object whose ability it was, when the pattern asks about it
        // ("an ability of enchanted creature"), before the player.
        E::AbilityActivated { .. } => hit,
        E::DamageDealt { source, .. } => hit.or(Some(*source)),
        E::SourceDealtDamage { source, .. } => Some(*source),
        E::RecipientDealtDamage { object, .. } => hit.or(*object),
        E::Targeted { by, .. }
        | E::PlayerTargeted { by, .. }
        | E::TargetsChosen { by, .. }
        | E::PutOnStackWithOneTarget { entry: by, .. } => Some(*by),
        E::ManaAbilityResolved { source, .. } => Some(*source),
        E::AbilityTriggered { ability, .. } => Some(*ability),
        E::ManifestedDread { milled, .. } => milled.first().copied(),
        E::Discovered { card, .. } => *card,
        E::ZoneChange { object, .. }
        | E::Entered { object, .. }
        | E::Sacrificed { object, .. }
        | E::Destroyed { object, .. }
        | E::Discarded { card: object, .. }
        | E::SpellCast { spell: object, .. }
        | E::SpellCountered { spell: object, .. }
        | E::SpellCopied { spell: object, .. }
        | E::CountersPut { object, .. }
        | E::CountersRemoved { object, .. }
        | E::Tapped { object, .. }
        | E::Untapped { object }
        | E::PhasedOut { object }
        | E::PhasedIn { object }
        | E::UntappedAsTurnBegan { object, .. }
        | E::Crewed { object, .. }
        | E::DidntAttack { object }
        | E::Enlisted {
            attacker: object, ..
        }
        | E::Exerted {
            permanent: object, ..
        }
        | E::BecameSaddled { object }
        | E::Regenerated { object }
        | E::BecamePlotted { object, .. }
        | E::BecameAttached { object, .. }
        | E::BecameRenowned { object }
        | E::FinalChapterResolved { object }
        | E::Fought { object, .. }
        | E::BecameMonstrous { object, .. }
        | E::RevealedAsDrawn { card: object, .. }
        | E::LandPlayed { land: object, .. }
        | E::Connived { object, .. }
        | E::Explored { object, .. }
        | E::Championed { object, .. }
        | E::Descended { card: object, .. }
        | E::Milled { card: object, .. }
        | E::Exploited {
            exploiter: object, ..
        }
        | E::Trained { object }
        | E::Mentored { mentor: object, .. }
        | E::EchoPaid { object }
        | E::CumulativeUpkeepPaid { object, .. }
        | E::CumulativeUpkeepUnpaid { object, .. }
        | E::Evolved { object }
        | E::Transformed { object }
        | E::Mutated { object }
        | E::ControlChanged { object, .. }
        | E::TurnedFaceUp { object, .. }
        | E::DoorUnlocked { object, .. }
        | E::BecameSolved { object, .. }
        | E::Foretold { card: object, .. }
        | E::FullyUnlocked { object, .. }
        | E::LevelBecame { object, .. } => Some(*object),
        E::RoomEntered { dungeon, .. } => Some(*dungeon),
        E::RingTempted { bearer, .. } => *bearer,
        E::ShieldPrevented { source, .. } => *source,
        E::Cycled { .. }
        | E::Bent { .. }
        | E::Foraged { .. }
        | E::Clashed { .. }
        | E::PlayerLost { .. }
        | E::Investigated { .. }
        | E::CollectedEvidence { .. }
        | E::GaveGift { .. }
        | E::CommittedCrime { .. }
        | E::ModesChosen { .. }
        | E::ChoseAtRandom { .. }
        | E::GuessedOrMadePiles { .. }
        | E::TurnBegan { .. }
        | E::DamagePrevented { .. }
        | E::LifeGained { .. }
        | E::LifeLost { .. }
        | E::PlayersDealtCombatDamage { .. }
        | E::PlayersFinishedVoting { .. }
        | E::Drew { .. }
        | E::Shuffled { .. }
        | E::Scried { .. }
        | E::ScriedToBottom { .. }
        | E::Surveilled { .. }
        | E::FinishedMilling { .. }
        | E::Proliferated { .. }
        | E::Searched { .. }
        | E::CoinsFlipped { .. }
        | E::DieRolled { .. }
        | E::DungeonCompleted { .. }
        | E::BecameMonarch { .. }
        | E::TookInitiative { .. }
        | E::DayNightChanged { .. }
        | E::PlayerCountersPut { .. }
        | E::PlayerCountersRemoved { .. }
        | E::StepBegan { .. } => None,
    };
    let player = match event {
        // Rules 122.1 / 122.6: the player the counters were put on or
        // removed from.
        E::PlayerCountersPut { player, .. } | E::PlayerCountersRemoved { player, .. } => {
            Some(*player)
        }
        // Rule 508.1: the attacking player ("whenever an opponent attacks
        // ..., that player").
        E::Attacked { player, .. } => Some(*player),
        E::Entered { .. }
        | E::CountersPut { .. }
        | E::CountersRemoved { .. }
        | E::Tapped { .. }
        | E::Untapped { .. }
        | E::PhasedOut { .. }
        | E::PhasedIn { .. }
        | E::UntappedAsTurnBegan { .. }
        | E::Crewed { .. }
        | E::DidntAttack { .. }
        | E::Enlisted { .. }
        | E::Mentored { .. }
        | E::Exerted { .. }
        | E::BecameSaddled { .. }
        | E::Regenerated { .. }
        | E::BecameAttached { .. }
        | E::BecameRenowned { .. }
        | E::FinalChapterResolved { .. }
        | E::Fought { .. }
        | E::BecameMonstrous { .. }
        | E::PlayersDealtCombatDamage { .. }
        | E::PlayersFinishedVoting { .. }
        | E::ManaAbilityResolved { .. }
        | E::Blocks { .. }
        | E::Unblocked { .. }
        | E::Transformed { .. }
        | E::TurnedFaceUp { .. } => None,
        _ => event.players().first().copied(),
    };
    (object.map(Target::Object), player, event.amount(), None)
}

/// Rule 603.2: whether `trigger` (of ability `t` of object `id`, controlled by
/// `controller`) triggers on `event`, and what it's about each time it does;
/// `None` if it doesn't.
fn trigger_hits(
    s: &GameState,
    id: ObjectId,
    controller: PlayerId,
    t: &TriggeredAbility,
    trigger: &Trigger,
    event: &GameEvent,
) -> Option<Vec<Ride>> {
    // Rule 201.5a: text naming the object that granted the ability means it.
    let asker = Asker {
        granter: t.granted_by,
        ..Asker::new(controller, Some(id))
    };
    let hits: Vec<Ride> = match trigger {
        Trigger::On(filter) => history::live_hits(s, filter, event, asker)
            .into_iter()
            .map(|hit| rides_of(filter, event, hit))
            .collect(),
        // Rule 603.2c: about the object or player each event happened to.
        Trigger::OneOrMoreOnEach(filter) => history::live_hits(s, filter, event, asker)
            .into_iter()
            .map(|hit| recipient_ride(event, rides_of(filter, event, hit)))
            .collect(),
        // Rules 715.2b-c / 107.15a-b: a chapter ability triggers when lore
        // counters put on its Saga take their number from below N to at
        // least N, once for each of its numerals N so crossed.
        Trigger::Chapter(chapters) => match event {
            GameEvent::CountersPut {
                object,
                counter,
                count,
                total,
                ..
            } if *object == id && *counter == crate::object::CounterKind::lore() => chapters
                .iter()
                .filter(|n| total.saturating_sub(*count) < **n && *total >= **n)
                // Rule 702.155a: read ahead, the turn it entered.
                .filter(|n| crate::mechanics::read_ahead::chapter_may_trigger(s, id, **n, *total))
                // The numeral, for `saga::is_final_chapter`.
                .map(|n| {
                    let (object, player, _, related) = rides(event, Some(id));
                    (object, player, *n as i32, related)
                })
                .collect(),
            _ => vec![],
        },
        // Rules 603.2 / 603.2c: "whenever [A] or [B]": the first listed
        // trigger event this event matches, once.
        Trigger::AnyOf(list) => {
            return list
                .iter()
                .find_map(|one| trigger_hits(s, id, controller, t, one, event));
        }
        // Rule 603.2: "when [event] while [condition]": the condition is
        // part of the trigger event, so it's checked now and never again.
        Trigger::While { trigger, condition } => {
            if !crate::engine::resolve::condition_holds(s, condition, controller, Some(id), false) {
                return None;
            }
            return trigger_hits(s, id, controller, t, trigger, event);
        }
        // Rule 603.2c: "whenever one or more ...": once for the event,
        // however many objects it matches: each matching object is a hit,
        // which `queue` gathers into one triggered ability (with those of
        // the other events of the same group).
        // A pattern without an object pattern ("whenever you discard one or
        // more cards") matches every object the event is about, so "that
        // many" counts them, unless the event counts something itself
        // (damage, life, counters, attackers: its amount).
        Trigger::OneOrMore(filter) => {
            let player = event.players().first().copied();
            let hits = history::live_hits(s, filter, event, asker);
            let about = event.objects();
            // Rule 603.2c: a pattern with no object predicate over an event
            // about objects is about each of them ("whenever one or more
            // creatures attack": the attackers), unless the event's amount
            // is something else (damage, counters); an attack's amount is
            // just how many attackers there are.
            let amount_counts_objects = matches!(event, GameEvent::Attacked { .. });
            if hits == [None] && (event.amount() == 0 || amount_counts_objects) && !about.is_empty()
            {
                about
                    .into_iter()
                    .map(|o| (Some(Target::Object(o)), player, 0, None))
                    .collect()
            } else {
                hits.into_iter()
                    .map(|hit| (hit.map(Target::Object), player, event.amount(), None))
                    .collect()
            }
        }
        // Rule 603.2c: each counter an event puts or removes is an
        // occurrence of "a counter is put / removed".
        Trigger::EachCounter(filter) => {
            let counters = match event {
                GameEvent::CountersPut { count, .. }
                | GameEvent::PlayerCountersPut { count, .. }
                | GameEvent::CountersRemoved { count, .. }
                | GameEvent::PlayerCountersRemoved { count, .. } => *count as usize,
                _ => 0,
            };
            history::live_hits(s, filter, event, asker)
                .into_iter()
                .flat_map(|hit| {
                    let (object, player, _, related) = rides(event, hit);
                    std::iter::repeat_n((object, player, 1, related), counters)
                })
                .collect()
        }
        // Rule 603.2c: cards a player discards together are one event, so
        // not again while this ability's trigger for that player waits to
        // go on the stack.
        Trigger::DiscardsOneOrMore { who } => match event {
            GameEvent::Discarded { player, .. } => {
                let waiting = s.pending_triggers.iter().any(|p| {
                    p.source == id && p.triggering_player == Some(*player) && p.text == t.text
                });
                if GameState::who_ok(*who, *player, controller) && !waiting {
                    vec![(None, Some(*player), 0, None)]
                } else {
                    vec![]
                }
            }
            _ => vec![],
        },
        _ => combat_trigger_hits(s, id, controller, trigger, event)?
            .into_iter()
            .map(|(object, player, related)| (object, player, 0, related))
            .collect(),
    };
    (!hits.is_empty()).then_some(hits)
}

/// Rule 603.7: delayed triggered abilities that trigger on an event
/// ("when you next cast an instant or sorcery spell this turn"); each
/// triggers once (603.7b).
fn fire_delayed(s: &mut GameState, event: &GameEvent) {
    let GameEvent::SpellCast { spell, caster, .. } = event else {
        return;
    };
    let mut i = 0;
    while i < s.delayed_triggers.len() {
        let d = &s.delayed_triggers[i];
        let hit = match &d.at {
            DelayedAt::YouNextCast(filter) => {
                d.controller == *caster
                    && targets::object_matches(
                        s,
                        filter,
                        *spell,
                        Asker::new(d.controller, Some(d.source)),
                    )
            }
            DelayedAt::NextEndStep
            | DelayedAt::TapsForManaThisTurn(_)
            | DelayedAt::EndOfCombat
            | DelayedAt::NextUpkeep
            | DelayedAt::NextCleanup
            | DelayedAt::LoseControl { .. }
            | DelayedAt::LoseControlOfSource
            | DelayedAt::LeavesBattlefield { .. }
            | DelayedAt::WheneverUntilYourNextTurn(_)
            | DelayedAt::WheneverUntilEndOfYourNextTurn(_)
            | DelayedAt::WheneverForRestOfGame(_)
            | DelayedAt::WheneverForAsLongAs { .. }
            | DelayedAt::WheneverThisTurn(_)
            | DelayedAt::EndStepOfYourNextTurn
            | DelayedAt::EndStepOfExtraTurn(_)
            | DelayedAt::BeginningOfAddedCombat(_)
            | DelayedAt::NextEndStepOf(_)
            | DelayedAt::StepOfYourNextTurn(_)
            | DelayedAt::StepOfNextTurnOf(..)
            | DelayedAt::NextTime(_) => false,
        };
        if !hit {
            i += 1;
            continue;
        }
        let d = s.delayed_triggers.remove(i);
        queue_delayed_trigger(s, d, (Some(Target::Object(*spell)), Some(*caster), 0, None));
    }
}

/// The object a `DelayedAt::LeavesBattlefield` waits for, fixed as the
/// delayed ability was created (rule 603.7c). A game saved before it was
/// fixed by its id has one of the ability's targets instead.
pub(crate) fn waits_for(
    d: &crate::state::DelayedTrigger,
    target: &crate::effect::Objects,
) -> Option<ObjectId> {
    use crate::target::Predicate;
    match target {
        // "When this creature leaves the battlefield": its own source.
        crate::effect::Objects::This => Some(d.source),
        crate::effect::Objects::Target(i) => match d.targets.get(*i) {
            Some(Target::Object(id)) => Some(*id),
            _ => None,
        },
        crate::effect::Objects::Matching(f) => f.all.iter().find_map(|p| match p {
            Predicate::ObjectIn(ids) => ids.first().copied(),
            _ => None,
        }),
        _ => None,
    }
}

/// Rules 603.6c / 603.7: `old` left the battlefield and became `new` in
/// `to`. Delayed abilities waiting for it to go there trigger, referring to
/// the new object in place of the old (603.6c: the ability looks for it only
/// in the first zone it went to); those waiting for it to go elsewhere can
/// never trigger (400.7) and are dropped.
pub(crate) fn left_battlefield(s: &mut GameState, old: ObjectId, new: ObjectId, to: Zone) {
    let mut i = 0;
    while i < s.delayed_triggers.len() {
        let d = &s.delayed_triggers[i];
        let DelayedAt::LeavesBattlefield {
            target,
            to_graveyard,
            to_exile,
            elsewhere,
        } = &d.at
        else {
            i += 1;
            continue;
        };
        let (to_graveyard, to_exile, elsewhere) = (*to_graveyard, *to_exile, *elsewhere);
        if waits_for(d, target) != Some(old) {
            i += 1;
            continue;
        }
        let mut d = s.delayed_triggers.remove(i);
        let hit = match to {
            Zone::Graveyard(_) => to_graveyard,
            Zone::Exile => to_exile,
            _ => elsewhere,
        };
        if hit {
            for t in &mut d.targets {
                if *t == Target::Object(old) {
                    *t = Target::Object(new);
                }
            }
            queue_delayed_trigger(s, d, (Some(Target::Object(new)), None, 0, None));
        }
    }
}

/// Rule 603.2: an event happened. It is recorded (rule 700.1), then every
/// permanent's triggered abilities (and, for abilities that work from
/// graveyards, every graveyard card's) are checked against it, and the ones
/// that trigger are queued. This is the one place events are announced.
pub(crate) fn fire(s: &mut GameState, event: GameEvent) {
    history::record(s, event.clone());
    check_triggers(s, event);
}

/// Rule 603.2c: these events happened at the same time. Each is checked
/// with all of them recorded, so that an ability that looks back in time
/// (603.10) sees what was there before any of them.
pub(crate) fn fire_together(s: &mut GameState, events: Vec<GameEvent>) {
    for event in &events {
        history::record(s, event.clone());
    }
    for event in events {
        check_triggers(s, event);
    }
}

/// `fire`, for an event that is already recorded.
fn check_triggers(s: &mut GameState, event: GameEvent) {
    crate::engine::zones::end_exiles_until(s, &event);
    // Rule 702.195c: a designation the event gave (an enduring story) is
    // in place before the game checks what the event triggers.
    crate::mechanics::designations_before_triggers(s);
    let event = &event;
    crate::mechanics::noted_mana_value::note(s, event);
    // Rules 603.6a / 101.1: "[permanents] entering the battlefield don't
    // cause abilities to trigger": a static ability's effect overrides the
    // check of this event against every trigger condition ("abilities of
    // permanents your opponents control": against theirs only).
    let suppressed = match event {
        GameEvent::Entered { object, .. } => entering_doesnt_trigger(s, *object),
        _ => None,
    };
    if matches!(suppressed, Some(EnteringSuppressed::All)) {
        return;
    }
    // Rules 700.4 / 101.1: "creatures dying don't cause abilities to
    // trigger" (`StaticAbility::DyingDoesntTrigger`).
    let dying = dying_doesnt_trigger(s, event);
    fire_delayed(s, event);
    // Rule 113.6k: "when you cast this spell" can't trigger from the
    // battlefield, so it functions on the stack, for the spell itself.
    if let GameEvent::SpellCast { spell, .. } = event
        && let Some(obj) = s.object(*spell)
        && obj.zone == Zone::Stack
    {
        let (name, controller) = (obj.card.name.clone(), obj.controller);
        for (i, ability) in s.ability_list(*spell).iter().enumerate() {
            if let Ability::Triggered(t) = ability
                && t.trigger.is_cast_this_spell()
                && let Some(hits) = trigger_hits(s, *spell, controller, t, &t.trigger, event)
            {
                let doubled_by = doublers(s, *spell, Some(event), None);
                for (triggering, player, amount, related) in hits {
                    queue(
                        s,
                        &name,
                        *spell,
                        controller,
                        t,
                        Some(i),
                        triggering,
                        player,
                        amount,
                        related,
                        Some(event),
                        doubled_by.clone(),
                    );
                }
            }
        }
    }
    // Which abilities trigger is decided on the state as the event left it,
    // in one layer session; queueing them (below) changes nothing any
    // trigger condition reads.
    let hits = s.with_layers(|| {
        let s = &*s;
        let mut hits = vec![];
        let mut whenever = vec![];
        // Rule 603.7b: delayed "whenever" abilities with a stated duration
        // ("until your next turn", "this turn") trigger each time their
        // event happens, matched like abilities of their source.
        for d in &s.delayed_triggers {
            let (DelayedAt::WheneverUntilYourNextTurn(trigger)
            | DelayedAt::WheneverUntilEndOfYourNextTurn(trigger)
            | DelayedAt::WheneverThisTurn(trigger)) = &d.at
            else {
                continue;
            };
            let Ability::Triggered(t) =
                Ability::triggered((**trigger).clone(), vec![], d.effect.clone())
            else {
                continue;
            };
            let verdict = dying_verdict(&dying, trigger, d.source);
            if verdict == DyingVerdict::Stopped {
                continue;
            }
            for ride in trigger_hits(s, d.source, d.controller, &t, trigger, event)
                .into_iter()
                .flatten()
            {
                whenever.push((d.clone(), ride, verdict == DyingVerdict::Held));
            }
        }
        // Rule 114.1: emblems' abilities function from the command zone.
        for id in s.trigger_sources().map(|o| o.id) {
            if event.moved_onto_battlefield() == Some(id) {
                continue;
            }
            // Rule 603.10a: one entering in the same event as another leaves
            // (`Effect::AsOthersEnter`) wasn't there just before it.
            let entering_as_it_leaves = event.left_battlefield()
                && s.simultaneous_entries
                    .as_ref()
                    .is_some_and(|batch| batch.contains(&id));
            let hits_before = hits.len();
            let Some(obj) = s.object(id) else { continue };
            let Some(chars) = s.characteristics_arc(id) else {
                continue;
            };
            // Rule 708.5: a face-down source isn't named.
            let source = (id, obj.display_name(), obj.controller);
            // Rule 603.10a: leaves-the-battlefield abilities, and those
            // about cards leaving a graveyard or put into a hand or library,
            // look back in time: those it had just before permanents began
            // leaving in this group of events ("as long as you control a Cleric" with
            // the Cleric gone), the rest as it is now.
            match event
                .left_battlefield()
                .then(|| history::as_before_departures(s, id))
                .flatten()
            {
                Some(before) => {
                    let mut found = vec![];
                    collect_hits(
                        s,
                        source,
                        &chars.abilities,
                        event,
                        crate::ability::FunctionsIn::Battlefield,
                        &mut found,
                    );
                    found.retain(|h| !h.ability.trigger.looks_back());
                    let mut back = vec![];
                    collect_hits(
                        s,
                        source,
                        &before.abilities,
                        event,
                        crate::ability::FunctionsIn::Battlefield,
                        &mut back,
                    );
                    back.retain(|h| h.ability.trigger.looks_back());
                    hits.extend(found);
                    hits.extend(back);
                }
                None => {
                    // Rules 603.10d / 603.3a: abilities that trigger on
                    // losing control of a permanent look back in time: a
                    // permanent whose control changed in this group of
                    // events judges them by (and they're controlled by) the
                    // player who controlled it just before; the rest as it
                    // is now.
                    let before = matches!(event, GameEvent::ControlChanged { .. })
                        .then(|| history::controller_before_control_changes(s, id))
                        .flatten()
                        .filter(|p| *p != obj.controller);
                    match before {
                        Some(before) => {
                            let mut found = vec![];
                            collect_hits(
                                s,
                                source,
                                &chars.abilities,
                                event,
                                crate::ability::FunctionsIn::Battlefield,
                                &mut found,
                            );
                            found.retain(|h| !h.ability.trigger.is_losing_control());
                            let mut back = vec![];
                            let then = (id, source.1, before);
                            collect_hits(
                                s,
                                then,
                                &chars.abilities,
                                event,
                                crate::ability::FunctionsIn::Battlefield,
                                &mut back,
                            );
                            back.retain(|h| h.ability.trigger.is_losing_control());
                            hits.extend(found);
                            hits.extend(back);
                        }
                        None => collect_hits(
                            s,
                            source,
                            &chars.abilities,
                            event,
                            crate::ability::FunctionsIn::Battlefield,
                            &mut hits,
                        ),
                    }
                }
            }
            if entering_as_it_leaves {
                let mut i = 0;
                hits.retain(|h| {
                    i += 1;
                    i <= hits_before || !h.ability.trigger.looks_back()
                });
            }
        }
        // Rule 603.10a: a permanent that left the battlefield earlier in
        // the same group of simultaneous events looks back in time: its
        // leaves-the-battlefield abilities see the others leave ("whenever
        // another creature you control dies" when they die together). So do
        // its abilities about a card leaving a graveyard.
        let left_graveyard = matches!(
            event,
            GameEvent::ZoneChange {
                from: Zone::Graveyard(_),
                ..
            }
        );
        if event.left_battlefield() || left_graveyard {
            let this_one = event.objects().first().copied();
            for (id, lk) in history::departed_with(s, this_one) {
                let source = (id, lk.card.name.as_str(), lk.controller);
                let mut found = vec![];
                collect_hits(
                    s,
                    source,
                    &lk.card.abilities,
                    event,
                    crate::ability::FunctionsIn::Battlefield,
                    &mut found,
                );
                // Rule 603.6c: "put into a graveyard from anywhere" isn't a
                // leaves-the-battlefield ability, so it doesn't look back.
                found.retain(|h| match left_graveyard {
                    true => h.ability.trigger.looks_back(),
                    false => !doesnt_look_back(&h.ability.trigger),
                });
                hits.extend(found);
            }
        }
        // Rules 702.110b / 603.10a: exploiting a creature is sacrificing it,
        // so abilities that trigger on it look back in time: those of the
        // creature sacrificed, as it last existed, see it too ("whenever a
        // creature you control exploits a creature"), its "when this
        // creature exploits" if it sacrificed itself. An exploiter that
        // had left before that doesn't see it.
        if let GameEvent::Exploited {
            exploiter,
            sacrificed,
            last_known,
            ..
        } = event
        {
            let itself = s
                .object(*sacrificed)
                .is_some_and(|o| o.came_from(*exploiter));
            let source = if itself { *exploiter } else { *sacrificed };
            collect_hits(
                s,
                (source, last_known.card.name.as_str(), last_known.controller),
                &last_known.card.abilities,
                event,
                crate::ability::FunctionsIn::Battlefield,
                &mut hits,
            );
        }
        // Rule 603.10a: the cards this group of events moved from the
        // battlefield weren't in a graveyard just before it, so their
        // graveyard abilities that look back (a leaves-the-battlefield
        // trigger condition, "whenever a creature you control dies while
        // this card is in your graveyard") don't see it; ones that look
        // forward ("put into a graveyard from anywhere") do.
        let departed: Vec<ObjectId> = if event.left_battlefield() {
            let this_one = event.objects().first().copied();
            this_one
                .into_iter()
                .chain(
                    history::departed_with(s, this_one)
                        .into_iter()
                        .map(|(id, _)| id),
                )
                .collect()
        } else {
            vec![]
        };
        // Rule 113.6: abilities that function from a graveyard, controlled
        // by the card's owner.
        for p in &s.players {
            for &id in &p.graveyard {
                let Some(obj) = s.object(id) else { continue };
                let source = (id, obj.card.name.as_str(), p.id);
                // Rule 113.6b: its abilities as they are now, those granted
                // to it there included.
                let Some(chars) = s.characteristics_arc(id) else {
                    continue;
                };
                let mut found = vec![];
                collect_hits(
                    s,
                    source,
                    &chars.abilities,
                    event,
                    crate::ability::FunctionsIn::Graveyard,
                    &mut found,
                );
                if departed.contains(&id) {
                    found.retain(|h| !h.ability.trigger.looks_back());
                }
                hits.extend(found);
            }
        }
        // Rules 603.10a / 113.6b: a card leaving a graveyard (not for
        // another graveyard) looks back: its abilities that worked there,
        // as it last existed there, see it leave ("when this card is put
        // into your hand from your graveyard"), the card in its new zone
        // being their source.
        if let GameEvent::ZoneChange {
            object,
            from: Zone::Graveyard(owner),
            to,
            last_known: Some(lk),
            ..
        } = event
            && !matches!(to, Zone::Graveyard(_))
            && s.object(*object).is_some()
        {
            let source = (*object, lk.card.name.as_str(), *owner);
            collect_hits(
                s,
                source,
                &lk.card.abilities,
                event,
                crate::ability::FunctionsIn::Graveyard,
                &mut hits,
            );
        }
        // Rule 113.6b: abilities that function in exile, of face-up cards
        // there, controlled by the card's owner.
        for &id in &s.exile {
            let Some(obj) = s.object(id) else { continue };
            if obj.face_down {
                continue;
            }
            let source = (id, obj.card.name.as_str(), obj.owner);
            let zone = crate::ability::FunctionsIn::Exile;
            // Rule 113.6b: its abilities as they are now, those an effect
            // granted it in exile included ("it gains '... if this card is
            // exiled ...'").
            let Some(chars) = s.characteristics_arc(id) else {
                continue;
            };
            collect_hits(s, source, &chars.abilities, event, zone, &mut hits);
        }
        // Rule 113.6b: abilities that function in the command zone, of the
        // cards there, controlled by the card's owner.
        for &id in &s.command {
            let Some(obj) = s.object(id).filter(|o| o.is_card_in_command_zone()) else {
                continue;
            };
            let source = (id, obj.card.name.as_str(), obj.owner);
            let zone = crate::ability::FunctionsIn::Command;
            let Some(chars) = s.characteristics_arc(id) else {
                continue;
            };
            collect_hits(s, source, &chars.abilities, event, zone, &mut hits);
        }
        // Rule 603.6a: the abilities of permanents an
        // `EnteringDoesntTrigger` names don't trigger on this entering.
        if let Some(suppressed) = &suppressed {
            hits.retain(|h| !suppressed.covers(s, h.source));
        }
        // Rule 700.4: "creatures dying don't cause abilities to trigger".
        hits.retain(|h| {
            dying_verdict(&dying, &h.ability.trigger, h.source) != DyingVerdict::Stopped
        });
        let (held, mut hits): (Vec<Hit>, Vec<Hit>) = hits.into_iter().partition(|h| {
            dying_verdict(&dying, &h.ability.trigger, h.source) == DyingVerdict::Held
                || permanent_must_stay(s, h, event)
        });
        // Rule 603.2d: how many times each triggers.
        for h in &mut hits {
            h.doubled_by = doublers(s, h.source, Some(event), None);
        }
        let held: Vec<HeldTrigger> = held
            .into_iter()
            .map(|h| HeldTrigger {
                unless: match dying_verdict(&dying, &h.ability.trigger, h.source) {
                    DyingVerdict::Held => dying.as_ref().map(|d| d.now.clone()).unwrap_or_default(),
                    _ => vec![],
                },
                permanent: permanent_must_stay(s, &h, event).then_some(h.source),
                place: s.pending_triggers.len() as u32,
                event: event.clone(),
                held: HeldAbility::Ability {
                    doubled_by: doublers(s, h.source, Some(event), None),
                    source: h.source,
                    source_name: h.name,
                    controller: h.controller,
                    ability: Box::new(h.ability),
                    index: h.index,
                    triggering: h.triggering,
                    triggering_player: h.player,
                    event_amount: h.amount,
                    triggering_related: h.related,
                },
            })
            .collect();
        (hits, whenever, held)
    });
    let (hits, whenever, held) = hits;
    s.held_triggers.extend(held);
    let unless = dying.as_ref().map(|d| d.now.clone()).unwrap_or_default();
    // Rules 702.179d / 727.2 / 729.1: the abilities players have without a source.
    let inherent = crate::mechanics::inherent_triggers(s, event);
    // Rule 603.7b: a delayed "whenever" ability with a stated duration
    // triggers each time (it stays); like any delayed triggered ability
    // (603.7c) it keeps the objects of the resolution that created it ("that
    // creature").
    for (d, (triggering, player, amount, related), hold) in whenever {
        let related = related.or_else(|| event.related(triggering));
        if hold {
            s.held_triggers.push(HeldTrigger {
                unless: unless.clone(),
                permanent: None,
                place: s.pending_triggers.len() as u32,
                event: event.clone(),
                held: HeldAbility::Delayed {
                    trigger: Box::new(d),
                    triggering,
                    triggering_player: player,
                    event_amount: amount,
                    triggering_related: related,
                },
            });
            continue;
        }
        // Rules 603.2c / 603.7b: a delayed "whenever one or more ..."
        // triggers once for events that happen at the same time: not again
        // while each delayed ability like it (one per instance) already
        // waits to go on the stack for this group of events.
        let group = match &d.at {
            DelayedAt::WheneverUntilYourNextTurn(t)
            | DelayedAt::WheneverUntilEndOfYourNextTurn(t)
            | DelayedAt::WheneverThisTurn(t)
                if is_one_or_more(t) =>
            {
                Some(s.history.group)
            }
            _ => None,
        };
        // Rule 603.2c: the object of each of those events joins it ("them",
        // "that many").
        let joins = match triggering {
            Some(Target::Object(o)) if group.is_some() => Some(o),
            _ => None,
        };
        let counts_counters = matches!(event, GameEvent::CountersPut { .. });
        if let Some(group) = group {
            let instances = s.delayed_triggers.iter().filter(|o| **o == d).count();
            let mut waiting = 0;
            for p in s.pending_triggers.iter_mut().filter(|p| {
                p.group == Some(group)
                    && p.ability_index.is_none()
                    && p.source == d.source
                    && p.controller == d.controller
                    && p.effect == d.effect
                    && p.preset_targets == d.targets
            }) {
                waiting += 1;
                if counts_counters {
                    p.event_amount += amount;
                } else if let Some(o) = joins.filter(|o| !p.group_objects.contains(o)) {
                    p.group_objects.push(o);
                    p.event_amount = p.group_objects.len() as i32;
                }
            }
            if waiting >= instances.max(1) {
                continue;
            }
        }
        queue_delayed_trigger(s, d, (triggering, player, amount, related));
        if group.is_some()
            && let Some(p) = s.pending_triggers.last_mut()
        {
            p.group = group;
            if let Some(o) = joins {
                p.group_objects = vec![o];
                if !counts_counters {
                    p.event_amount = 1;
                }
            }
        }
    }
    // Rules 603.7b-c: delayed abilities "for the rest of the game" trigger
    // each time, with the objects they were created about; "the next time"
    // ones once (and are gone).
    let forever: Vec<(DelayedTrigger, Riders, bool)> = s.with_layers(|| {
        s.delayed_triggers
            .iter()
            .filter_map(|d| match &d.at {
                DelayedAt::WheneverForRestOfGame(trigger)
                | DelayedAt::NextTime(trigger)
                | DelayedAt::WheneverForAsLongAs { trigger, .. } => {
                    let verdict = dying_verdict(&dying, trigger, d.source);
                    if verdict == DyingVerdict::Stopped {
                        return None;
                    }
                    let Ability::Triggered(t) =
                        Ability::triggered((**trigger).clone(), vec![], d.effect.clone())
                    else {
                        return None;
                    };
                    let hits = trigger_hits(s, d.source, d.controller, &t, &t.trigger, event)?;
                    let (object, player, amount, related) =
                        hits.first().copied().unwrap_or(NO_RIDERS);
                    let related = related.or_else(|| event.related(object));
                    Some((
                        d.clone(),
                        (object, player, amount, related),
                        verdict == DyingVerdict::Held,
                    ))
                }
                _ => None,
            })
            .collect()
    });
    for (d, riders, hold) in forever {
        if hold {
            let (triggering, triggering_player, event_amount, triggering_related) = riders;
            s.held_triggers.push(HeldTrigger {
                unless: unless.clone(),
                permanent: None,
                place: s.pending_triggers.len() as u32,
                event: event.clone(),
                held: HeldAbility::Delayed {
                    trigger: Box::new(d),
                    triggering,
                    triggering_player,
                    event_amount,
                    triggering_related,
                },
            });
            continue;
        }
        if matches!(d.at, DelayedAt::NextTime(_)) {
            s.delayed_triggers.retain(|other| *other != d);
        }
        queue_delayed_trigger(s, d, riders);
    }
    for h in hits {
        queue(
            s,
            &h.name,
            h.source,
            h.controller,
            &h.ability,
            h.index,
            h.triggering,
            h.player,
            h.amount,
            h.related,
            Some(event),
            h.doubled_by,
        );
    }
    for ability in inherent {
        queue_sourceless(s, ability, event);
    }
    // Rule 702.29c: "when you cycle this card" triggers from whatever zone
    // the cycled card winds up in; 603.2f: not if it went somewhere hidden
    // (it was never visible to all players).
    if let GameEvent::Cycled { player, card, .. } = event
        && let Some(obj) = s.object(*card)
        && !matches!(obj.zone, Zone::Hand(_) | Zone::Library(_))
    {
        let name = obj.card.name.clone();
        let abilities = obj.card.abilities.clone();
        for (i, ability) in abilities.iter().enumerate() {
            if let Ability::Triggered(t) = ability
                && any_event(&t.trigger, &|e| *e == Trigger::CycleThis)
            {
                let doubled_by = doublers(s, *card, Some(event), None);
                queue(
                    s,
                    &name,
                    *card,
                    *player,
                    t,
                    Some(i),
                    None,
                    Some(*player),
                    0,
                    None,
                    Some(event),
                    doubled_by,
                );
            }
        }
    }
    // Rule 113.6k: "when this card becomes plotted" can't trigger from the
    // battlefield; it functions in exile, where the card becomes plotted
    // (702.170a, 702.170c).
    if let GameEvent::BecamePlotted { object, player } = event
        && let Some(obj) = s.object(*object)
        && obj.zone == Zone::Exile
    {
        let name = obj.card.name.clone();
        let abilities = obj.card.abilities.clone();
        for (i, ability) in abilities.iter().enumerate() {
            if let Ability::Triggered(t) = ability
                && any_event(&t.trigger, &|e| *e == Trigger::BecomesPlotted)
            {
                let doubled_by = doublers(s, *object, Some(event), None);
                queue(
                    s,
                    &name,
                    *object,
                    *player,
                    t,
                    Some(i),
                    None,
                    Some(*player),
                    0,
                    None,
                    Some(event),
                    doubled_by,
                );
            }
        }
    }
    // Rule 701.9a: "when you discard this card" triggers from whatever zone
    // the discarded card winds up in; 603.2f: not from a hidden one.
    if let GameEvent::Discarded {
        player,
        card,
        cause,
    } = event
        && let Some(obj) = s.object(*card)
        && !matches!(obj.zone, Zone::Hand(_) | Zone::Library(_))
    {
        let name = obj.card.name.clone();
        let abilities = obj.card.abilities.clone();
        for (i, ability) in abilities.iter().enumerate() {
            if let Ability::Triggered(t) = ability
                && any_event(&t.trigger, &|e| match e {
                    Trigger::DiscardThis => true,
                    // Rule 603.2: what caused the discard.
                    Trigger::DiscardThisCausedBy(who) => {
                        cause.is_some_and(|c| GameState::who_ok(*who, c, *player))
                    }
                    _ => false,
                })
            {
                let doubled_by = doublers(s, *card, Some(event), None);
                queue(
                    s,
                    &name,
                    *card,
                    *player,
                    t,
                    Some(i),
                    None,
                    Some(*player),
                    0,
                    None,
                    Some(event),
                    doubled_by,
                );
            }
        }
    }
    // Rule 603.10a: the object that left the battlefield (dying, sacrificed
    // or departing) looks back: its own "when this dies" / "whenever this
    // or another creature dies" / "when this leaves the battlefield"
    // abilities trigger too.
    if !event.left_battlefield() {
        return;
    }
    let (object, last_known) = match event {
        GameEvent::ZoneChange {
            object,
            last_known: Some(lk),
            ..
        }
        | GameEvent::Sacrificed {
            object,
            last_known: lk,
            ..
        }
        | GameEvent::Destroyed {
            object,
            last_known: lk,
            ..
        } => (*object, lk.clone()),
        _ => return,
    };
    for (i, ability) in last_known.card.abilities.iter().enumerate() {
        let Ability::Triggered(t) = ability else {
            continue;
        };
        // Rules 113.6k / 603.10a: one that works from the graveyard didn't
        // work where it looks back to; if the card went to a graveyard, it
        // was checked there.
        if !t
            .functions_in
            .covers(crate::ability::FunctionsIn::Battlefield)
        {
            continue;
        }
        // Rule 700.4: "creatures dying don't cause abilities to trigger"
        // (its own abilities are never held: they're the dying card's).
        if dying_verdict(&dying, &t.trigger, object) == DyingVerdict::Stopped {
            continue;
        }
        if let Some((triggering, player, amount, related)) =
            own_leave_hit(s, &t.trigger, event, object, last_known.controller)
        {
            let doubled_by = doublers(s, object, Some(event), Some(&last_known));
            queue(
                s,
                &last_known.card.name,
                object,
                last_known.controller,
                t,
                Some(i),
                triggering,
                player,
                amount,
                related,
                Some(event),
                doubled_by,
            );
        }
    }
}

/// Rule 603.2c: whether the trigger condition is, or ("whenever [A] or
/// [B]") has among its alternatives, a trigger event `is` accepts.
fn any_event(trigger: &Trigger, is: &dyn Fn(&Trigger) -> bool) -> bool {
    match trigger {
        Trigger::AnyOf(list) => list.iter().any(|t| any_event(t, is)),
        t => is(t),
    }
}

/// Rule 603.10a: whether a trigger of the object that just left the
/// battlefield matches its own departure: an event pattern about "this" or
/// about any matching object (not "another"), with the object as it last
/// existed; inside "whenever [A] or [B]" (rule 603.2c), the one that
/// matches.
fn own_leave_hit(
    s: &GameState,
    trigger: &Trigger,
    event: &GameEvent,
    object: ObjectId,
    controller: PlayerId,
) -> Option<Ride> {
    match trigger {
        // Rule 603.2c: "whenever one or more [permanents] leave the
        // battlefield" (once for the group, or once on each) is a
        // leaves-the-battlefield ability too: the departing permanent sees
        // itself among them.
        Trigger::On(filter) | Trigger::OneOrMore(filter) | Trigger::OneOrMoreOnEach(filter) => {
            if filter.object_filter()?.is_other() || doesnt_look_back(trigger) {
                return None;
            }
            // The departing object is the source itself, also where "this"
            // is one alternative ("this creature or another creature with
            // flying", 603.2c).
            let mut own = filter.clone();
            for p in &mut own.when {
                if let EventPredicate::Object(o) = p {
                    *o = without_itself(o.clone());
                }
            }
            // Rule 607.2d: what was chosen for it still is.
            let asker = Asker::new(controller, Some(object));
            let hit = *history::live_hits(s, &own, event, asker).first()?;
            Some(match trigger {
                // As `trigger_hits` rides a "one or more" hit: gathered
                // with the group's others by `queue`.
                Trigger::OneOrMore(_) => (
                    hit.map(Target::Object),
                    event.players().first().copied(),
                    event.amount(),
                    None,
                ),
                _ => rides_of(&own, event, hit),
            })
        }
        // "Whenever [event] during [your] [step]": only during that step.
        Trigger::During {
            trigger,
            step,
            yours,
        } => (crate::lookups::step_now(s, |now| now == *step)
            && (!*yours || s.turn.active_player == controller))
            .then(|| own_leave_hit(s, trigger, event, object, controller))?,
        Trigger::AnyOf(list) => list
            .iter()
            .find_map(|t| own_leave_hit(s, t, event, object, controller)),
        // Rule 603.2: a condition that's part of the trigger event.
        Trigger::While { trigger, condition } => {
            crate::engine::resolve::condition_holds(s, condition, controller, Some(object), false)
                .then(|| own_leave_hit(s, trigger, event, object, controller))?
        }
        _ => None,
    }
}

/// Rules 603.6c / 603.10a: a trigger condition about a card being put into
/// a graveyard or exile without saying "from the battlefield" ("whenever a
/// creature card is put into your graveyard from anywhere") is never a
/// leaves-the-battlefield ability, even when what moved was a permanent, so
/// it doesn't look back in time: a permanent with it that leaves at the
/// same time doesn't see the event.
fn doesnt_look_back(trigger: &Trigger) -> bool {
    match trigger {
        Trigger::On(f) | Trigger::OneOrMore(f) | Trigger::OneOrMoreOnEach(f) => {
            f.kind == EventKind::ZoneChange && !f.looks_back()
        }
        Trigger::During { trigger, .. } | Trigger::While { trigger, .. } => {
            doesnt_look_back(trigger)
        }
        Trigger::AnyOf(list) => list.iter().all(doesnt_look_back),
        _ => false,
    }
}

/// Rule 603.10a: `filter` for the source's own departure: "this" holds,
/// at the top level and in each "any of" alternative.
fn without_itself(filter: ObjectFilter) -> ObjectFilter {
    let mut f = filter.without(&Predicate::Source(SourceRelation::Itself));
    for p in &mut f.all {
        if let Predicate::AnyOf(alternatives) = p {
            *alternatives = alternatives.drain(..).map(without_itself).collect();
        }
    }
    f
}

/// Which abilities `entered` entering the battlefield doesn't cause to
/// trigger, by the static abilities that say so
/// (`StaticAbility::EnteringDoesntTrigger`).
enum EnteringSuppressed {
    /// Every ability.
    All,
    /// The abilities of permanents matching any of these filters, each with
    /// the static's controller and source.
    Of(Vec<(ObjectFilter, PlayerId, ObjectId)>),
}

impl EnteringSuppressed {
    /// Whether the abilities of `source` are kept from triggering.
    fn covers(&self, s: &GameState, source: ObjectId) -> bool {
        match self {
            EnteringSuppressed::All => true,
            EnteringSuppressed::Of(filters) => filters.iter().any(|(f, controller, src)| {
                s.object(source).is_some_and(|o| o.is_on_battlefield())
                    && targets::object_matches(s, f, source, Asker::new(*controller, Some(*src)))
            }),
        }
    }
}

fn entering_doesnt_trigger(s: &GameState, entered: ObjectId) -> Option<EnteringSuppressed> {
    let mut of = vec![];
    for (src, _, st) in crate::engine::replacement::static_effects_like(s, None, |st| {
        matches!(
            st,
            crate::ability::StaticAbility::EnteringDoesntTrigger { .. }
        )
    }) {
        if let crate::ability::StaticAbility::EnteringDoesntTrigger { filter, sources } = st
            && targets::object_matches(
                s,
                &filter,
                entered,
                Asker::new(src.controller, Some(src.id)),
            )
        {
            match sources {
                None => return Some(EnteringSuppressed::All),
                Some(f) => of.push((f, src.controller, src.id)),
            }
        }
    }
    (!of.is_empty()).then_some(EnteringSuppressed::Of(of))
}

/// A creature died (rule 700.4) while a `StaticAbility::DyingDoesntTrigger`
/// covered it: which abilities that death doesn't cause to trigger.
struct DyingSuppressed {
    /// The card in the graveyard.
    died: ObjectId,
    /// The sources of the statics covering it that are on the battlefield
    /// now. Rule 603.10a: a static whose source was on the battlefield
    /// before the event (still there, or left in the same group of
    /// events, the dying creature itself included) stops abilities that
    /// look back in time (leaves-the-battlefield abilities, 603.6c); one
    /// still there after the whole group of events also stops abilities
    /// that don't look back ("put into a graveyard from anywhere"), other
    /// than the dying card's own (the Hushbringer rulings).
    now: Vec<ObjectId>,
}

/// What a creature's death does to a triggered ability it would trigger.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DyingVerdict {
    Triggers,
    Stopped,
    /// It doesn't look back: it triggers only if no covering static's
    /// source is on the battlefield once the group of simultaneous events
    /// is over (`HeldTrigger`).
    Held,
}

fn dying_verdict(
    dying: &Option<DyingSuppressed>,
    trigger: &Trigger,
    source: ObjectId,
) -> DyingVerdict {
    let Some(dying) = dying else {
        return DyingVerdict::Triggers;
    };
    if trigger.is_leaves_the_battlefield() {
        DyingVerdict::Stopped
    } else if source == dying.died || dying.now.is_empty() {
        DyingVerdict::Triggers
    } else {
        DyingVerdict::Held
    }
}

/// Rule 603.10: whether `h`, an ability of a permanent that doesn't look
/// back in time, triggers only if that permanent is still on the
/// battlefield once the events simultaneous with `event` are over.
fn permanent_must_stay(s: &GameState, h: &Hit, event: &GameEvent) -> bool {
    matches!(event, GameEvent::ZoneChange { .. })
        && doesnt_look_back(&h.ability.trigger)
        && s.object(h.source).is_some_and(|o| o.is_on_battlefield())
}

/// Rules 603.10 / 603.2c: the end of a group of simultaneous events: each
/// `HeldTrigger` triggers, in the place it had among those waiting, if its
/// permanent is still on the battlefield and none of its statics' sources
/// is (they left at the same time as the creature), and is gone otherwise.
pub(crate) fn release_held(s: &mut GameState) {
    if s.held_triggers.is_empty() {
        return;
    }
    let mut released = 0;
    for h in std::mem::take(&mut s.held_triggers) {
        let there = |id: &ObjectId| s.object(*id).is_some_and(|o| o.is_on_battlefield());
        if h.unless.iter().any(there) || !h.permanent.iter().all(there) {
            continue;
        }
        let waiting = s.pending_triggers.len();
        match h.held {
            HeldAbility::Ability {
                source,
                source_name,
                controller,
                ability,
                index,
                triggering,
                triggering_player,
                event_amount,
                triggering_related,
                doubled_by,
            } => queue(
                s,
                &source_name,
                source,
                controller,
                &ability,
                index,
                triggering,
                triggering_player,
                event_amount,
                triggering_related,
                Some(&h.event),
                doubled_by,
            ),
            HeldAbility::Delayed {
                trigger,
                triggering,
                triggering_player,
                event_amount,
                triggering_related,
            } => {
                if matches!(trigger.at, DelayedAt::NextTime(_)) {
                    let before = s.delayed_triggers.len();
                    s.delayed_triggers.retain(|other| *other != *trigger);
                    if s.delayed_triggers.len() == before {
                        continue;
                    }
                }
                queue_delayed_trigger(
                    s,
                    *trigger,
                    (
                        triggering,
                        triggering_player,
                        event_amount,
                        triggering_related,
                    ),
                );
            }
        }
        let place = h.place as usize + released;
        let more = s.pending_triggers.len().saturating_sub(waiting);
        if more > 0 && place < waiting {
            s.pending_triggers[place..].rotate_right(more);
        }
        released += more;
    }
}

/// Rules 700.4 / 101.1: the event is a permanent dying, judged as it last
/// existed on the battlefield, that a `StaticAbility::DyingDoesntTrigger`
/// covers.
fn dying_doesnt_trigger(s: &GameState, event: &GameEvent) -> Option<DyingSuppressed> {
    let GameEvent::ZoneChange {
        object,
        from: Zone::Battlefield,
        to: Zone::Graveyard(_),
        last_known: Some(lk),
        melded_card: false,
        ..
    } = event
    else {
        return None;
    };
    let (mut covered, mut now) = (false, vec![]);
    for (src, _, st) in crate::engine::replacement::static_effects_like(s, None, |st| {
        matches!(st, crate::ability::StaticAbility::DyingDoesntTrigger { .. })
    }) {
        if let crate::ability::StaticAbility::DyingDoesntTrigger { filter } = &st
            && targets::matches_last_known(
                s,
                filter,
                &lk.card,
                lk.controller,
                lk.token,
                *object,
                Asker::new(src.controller, Some(src.id)),
            )
        {
            covered = true;
            if s.object(src.id).is_some_and(|o| o.is_on_battlefield()) && !now.contains(&src.id) {
                now.push(src.id);
            }
        }
    }
    covered.then_some(DyingSuppressed { died: *object, now })
}

/// A triggered ability that triggered, to be queued.
struct Hit {
    /// Rule 603.2d: what makes it trigger an additional time (`doublers`).
    doubled_by: Vec<(ObjectId, u32)>,
    source: ObjectId,
    name: String,
    controller: PlayerId,
    ability: TriggeredAbility,
    index: Option<usize>,
    triggering: Option<Target>,
    player: Option<PlayerId>,
    amount: i32,
    related: Option<Target>,
}

/// Checks one object's triggered abilities against an event and collects
/// the ones that function from `zone` (rule 113.6). Ability indices are
/// positions in `abilities`.
fn collect_hits(
    s: &GameState,
    (id, name, controller): (ObjectId, &str, PlayerId),
    abilities: &[Ability],
    event: &GameEvent,
    zone: crate::ability::FunctionsIn,
    out: &mut Vec<Hit>,
) {
    for (i, ability) in abilities.iter().enumerate() {
        let Ability::Triggered(t) = ability else {
            continue;
        };
        // Rule 113.6b: an ability that says it works from the graveyard
        // works only there (and the others only on the battlefield).
        // Rule 113.6k: one that works from the graveyard doesn't work on the
        // battlefield.
        if !t.functions_in.covers(zone) {
            continue;
        }
        // Rules 702.21a / 101.1: "ward abilities of [it] don't trigger".
        if t.ward && crate::mechanics::ward::ward_doesnt_trigger(s, id) {
            continue;
        }
        // "Whenever [event] during [your] [step]": only during that step.
        let during;
        let t = if let Trigger::During {
            trigger,
            step,
            yours,
        } = &t.trigger
        {
            if !crate::lookups::step_now(s, |now| now == *step)
                || (*yours && s.turn.active_player != controller)
            {
                continue;
            }
            during = TriggeredAbility {
                trigger: (**trigger).clone(),
                ..t.clone()
            };
            &during
        } else {
            t
        };
        if let Some(hits) = trigger_hits(s, id, controller, t, &t.trigger, event) {
            for (triggering, player, amount, related) in hits {
                out.push(Hit {
                    doubled_by: vec![],
                    source: id,
                    name: name.to_string(),
                    controller,
                    ability: t.clone(),
                    index: Some(i),
                    triggering,
                    player,
                    amount,
                    related,
                });
            }
        }
    }
}

/// Rule 603.10c: `attachment` (now this object, with `card` its
/// characteristics as it last existed while attached) became unattached
/// from `from`: its "whenever this becomes unattached" abilities trigger,
/// looking back in time, with `from` as the event's object.
pub(crate) fn became_unattached(
    s: &mut GameState,
    attachment: ObjectId,
    from: ObjectId,
    card: &CardDefinition,
    controller: PlayerId,
) {
    for (i, ability) in card.abilities.iter().enumerate() {
        if let Ability::Triggered(t) = ability
            && t.trigger == Trigger::BecomesUnattached
        {
            let doubled_by = doublers(s, attachment, None, None);
            queue(
                s,
                &card.name,
                attachment,
                controller,
                t,
                Some(i),
                Some(Target::Object(from)),
                None,
                0,
                None,
                None,
                doubled_by,
            );
        }
    }
}

/// Rule 603.10d: `object` stopped being controlled by `previous`: delayed
/// "when you lose control of it" abilities of that player trigger.
pub(crate) fn lost_control(s: &mut GameState, object: ObjectId, previous: PlayerId) {
    let mut i = 0;
    while i < s.delayed_triggers.len() {
        let d = &s.delayed_triggers[i];
        let hit = match d.at {
            DelayedAt::LoseControl { target } => {
                d.targets.get(target) == Some(&Target::Object(object))
            }
            DelayedAt::LoseControlOfSource => d.source == object,
            _ => false,
        } && d.controller == previous;
        if hit {
            let d = s.delayed_triggers.remove(i);
            queue_delayed_trigger(s, d, NO_RIDERS);
        } else {
            i += 1;
        }
    }
}

/// Rule 603.8: a state trigger triggers as soon as the game matches it, even
/// if only for a moment between two instructions of a spell or ability that
/// is resolving.
pub(crate) fn check_state_triggers_between_instructions(s: &mut GameState) {
    fn has_one(a: &Ability) -> bool {
        match a {
            Ability::Triggered(t) => {
                matches!(t.trigger, Trigger::State(_) | Trigger::StateOfEach(_))
            }
            Ability::Static(StaticAbility::GrantAbility { ability, .. }) => has_one(ability),
            Ability::Static(StaticAbility::SetCharacteristics { changes, .. }) => {
                changes.add_abilities.iter().any(has_one)
            }
            _ => false,
        }
    }
    // Few permanents have one: the layers aren't worked out without it.
    let possible = s
        .battlefield
        .iter()
        .filter_map(|id| s.object(*id))
        .any(|o| {
            let copied = o.chosen_copy_values.iter().flat_map(|c| &c.abilities);
            o.card.abilities.iter().chain(copied).any(has_one)
        })
        || s.granted_abilities().any(has_one);
    if possible {
        check_state_triggers(s);
    }
}

/// Rule 603.8: state triggers of permanents whose condition is true now
/// trigger, unless the same ability of the same object is already waiting
/// to go on the stack or on it. Returns whether any triggered.
pub(crate) fn check_state_triggers(s: &mut GameState) -> bool {
    // Found first, in one layer session (the check is read-only), then
    // queued.
    let found = s.with_layers(|| {
        let mut found = vec![];
        for &id in &s.battlefield {
            let Some(obj) = s.object(id) else { continue };
            let (controller, kicked) = (obj.controller, obj.kicked);
            for (i, ability) in s.ability_list(id).iter().enumerate() {
                let Ability::Triggered(t) = ability else {
                    continue;
                };
                // Whether it's waiting to go on the stack, or on it (for
                // `about`, one of the permanents it triggers for).
                let waiting = |about: Option<ObjectId>| {
                    let about = about.map(Target::Object);
                    // (One saved before identities were kept has its index.)
                    let identity = s.ability_identity(id, i);
                    let this = |was: &Option<AbilityIdentity>, index: Option<usize>| match was {
                        Some(was) => *was == identity,
                        None => index == Some(i),
                    };
                    s.abilities_on_stack().any(|e| {
                        e.source_object() == id
                            && this(&e.ability_identity, e.ability_index)
                            && (about.is_none() || e.roles.object == about)
                    }) || s.pending_triggers.iter().any(|p| {
                        p.source == id
                            && this(&p.ability_identity, p.ability_index)
                            && (about.is_none() || p.triggering == about)
                    })
                };
                match &t.trigger {
                    Trigger::State(condition) => {
                        if !waiting(None)
                            && crate::engine::resolve::condition_holds(
                                s,
                                condition,
                                controller,
                                Some(id),
                                kicked,
                            )
                        {
                            let name = obj.card.name.clone();
                            found.push((id, name, controller, t.clone(), i, None));
                        }
                    }
                    Trigger::StateOfEach(filter) => {
                        let asker = Asker::new(controller, Some(id));
                        for about in crate::engine::targets::matching_objects(s, filter, asker) {
                            if !waiting(Some(about)) {
                                let name = obj.card.name.clone();
                                found.push((id, name, controller, t.clone(), i, Some(about)));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        found
    });
    let before = s.pending_triggers.len();
    for (id, name, controller, t, i, about) in found {
        let doubled_by = doublers(s, id, None, None);
        queue(
            s,
            &name,
            id,
            controller,
            &t,
            Some(i),
            about.map(Target::Object),
            None,
            0,
            None,
            None,
            doubled_by,
        );
    }
    // Rule 603.4: one whose intervening "if" is false doesn't trigger.
    s.pending_triggers.len() > before
}

/// Rule 106.12a: whether `t`, an ability of `id` (controlled by
/// `controller`), triggers as `player` taps `source` for mana and it
/// produces `produced`, its intervening "if" included (603.4).
pub(crate) fn triggers_on_tapping(
    s: &GameState,
    t: &TriggeredAbility,
    id: ObjectId,
    controller: PlayerId,
    source: ObjectId,
    player: PlayerId,
    produced: &[ManaType],
) -> bool {
    let chosen = s.object(id).and_then(|o| o.chosen_color);
    let Some(tapped) = t.trigger.tapped_for_mana(chosen) else {
        return false;
    };
    // Of any ability: "causes you to add ...".
    if tapped.by_any_ability && player != controller {
        return false;
    }
    // "Tapped for [type] mana": the ability produced that type.
    tapped.mana.is_none_or(|m| produced.contains(&m))
        // Rule 113.7a: a permanent its mana ability's cost sacrificed (a
        // Treasure) as it last existed there.
        && targets::matches_now_or_last_known(
            s,
            tapped.what,
            source,
            Asker::new(controller, Some(id)),
        )
        && tapped.during.iter().all(|c| {
            crate::engine::resolve::condition_holds(s, c, controller, Some(id), false)
        })
        && t.condition.as_ref().is_none_or(|c| {
            let ctx = tapping_context(id, controller, source, player, produced);
            condition_holds_with(s, c, &ctx)
        })
}

/// Rule 106.12a: the triggered abilities that trigger as `player` taps
/// `source` for mana and its ability makes `produced`, in the order they resolve:
/// each with its source, controller, index and name; and those that trigger
/// as any ability of it, by tapping it (`tapped_by`) or not, has `player` add
/// mana.
fn triggered_by_tapping(
    s: &GameState,
    source: ObjectId,
    player: PlayerId,
    produced: &[ManaType],
    tapped_by: Option<PlayerId>,
) -> Vec<(ObjectId, PlayerId, TriggeredAbility, usize, String)> {
    // Decided in one layer session.
    let triggered = s.with_layers(|| {
        let mut out = vec![];
        for id in s.trigger_sources().map(|o| o.id) {
            let Some(controller) = s.object(id).map(|o| o.controller) else {
                continue;
            };
            let Some(chars) = s.characteristics_arc(id) else {
                continue;
            };
            for (index, ability) in chars.abilities.iter().enumerate() {
                let Ability::Triggered(t) = ability else {
                    continue;
                };
                let any_ability = |t: &TriggeredAbility| {
                    let color = Some(crate::mana::Color::White);
                    (t.trigger.tapped_for_mana(color)).is_some_and(|t| t.by_any_ability)
                };
                let who = if any_ability(t) {
                    Some(player)
                } else {
                    tapped_by
                };
                if who.is_some_and(|who| {
                    triggers_on_tapping(s, t, id, controller, source, who, produced)
                }) {
                    out.push((id, controller, t.clone(), index, chars.name.clone()));
                }
            }
        }
        out
    });
    // Rule 603.2d: a triggered mana ability that triggers additional times
    // resolves that many more times (one that uses the stack is queued so).
    triggered
        .into_iter()
        .flat_map(|one| {
            let times = match mana_added_by(&one.2.effect) {
                Some(_) => 1 + doublers(s, one.0, None, None).len(),
                None => 1,
            };
            vec![one; times]
        })
        .collect()
}

/// What a mana ability of `id` that triggered on `source` being tapped for
/// `produced` by `player` resolves with.
fn tapping_context(
    id: ObjectId,
    controller: PlayerId,
    source: ObjectId,
    player: PlayerId,
    produced: &[ManaType],
) -> ResolutionContext {
    let mut ctx = ResolutionContext::new(controller, id);
    ctx.roles = Roles {
        object: Some(Target::Object(source)),
        player: Some(player),
        other: None,
    };
    // "One mana of any type that land produced" (106.12a).
    ctx.mana_produced = produced.to_vec();
    ctx
}

/// Rules 106.1a / 106.12a: the types to choose among for each mana a
/// triggered mana ability adding `mana` asks for, `ctx` as
/// `tapping_context` makes it; empty when it asks for none.
fn mana_asked(s: &GameState, ctx: &ResolutionContext, mana: &ManaProduce) -> Vec<Vec<ManaType>> {
    let mut produced = ctx.mana_produced.clone();
    produced.sort();
    produced.dedup();
    let times = |count| crate::engine::resolve::amount(s, ctx, count).max(0) as usize;
    match mana {
        // "N mana in any combination of colors".
        ManaProduce::AnyCombination {
            count,
            options,
            colors_of,
        } => {
            let asker = Asker::new(ctx.controller, Some(ctx.source));
            vec![s.combination_types(options, colors_of.as_ref(), asker); times(count)]
        }
        // N mana, each of a type the ability produced.
        ManaProduce::AnyOfTypesProduced { count } => vec![produced; times(count)],
        // "One mana of any type that land produced", when it produced several.
        ManaProduce::OneOfTypesProduced if produced.len() > 1 => vec![produced],
        // "One mana of any color".
        mana => match s.mana_choices_of(
            ctx.controller,
            ctx.source,
            &Effect::produce(mana.clone()),
            &[],
        ) {
            options if options.is_empty() => vec![],
            options => vec![options],
        },
    }
}

/// Rules 605.3b / 605.4a: what the triggered mana abilities that trigger as
/// `player` taps `source` for `produced` ask for, a mana at a time, in the
/// order `AdditionalCost::TriggeredManaChoice` names them: whose ability it
/// is, and the types to choose among.
pub(crate) fn triggered_mana_asked(
    s: &GameState,
    source: ObjectId,
    player: PlayerId,
    produced: &[ManaType],
) -> Vec<(ObjectId, Vec<ManaType>)> {
    triggered_by_tapping(s, source, player, produced, Some(player))
        .iter()
        .flat_map(|(id, controller, t, ..)| {
            let ctx = tapping_context(*id, *controller, source, player, produced);
            mana_added_by(&t.effect)
                .map_or(vec![], |mana| mana_asked(s, &ctx, mana))
                .into_iter()
                .map(|options| (*id, options))
        })
        .collect()
}

/// Rules 605.1b / 605.4 / 605.4a: an ability of `source` just had `to` add
/// the mana `produced`: an activated mana ability that `tapped_by` tapped
/// `source` for (106.12), or some other. Triggered mana abilities that trigger on that
/// resolve immediately, without the stack, right after the ability that
/// triggered them.
pub(crate) fn made_mana(
    s: &mut GameState,
    source: ObjectId,
    to: PlayerId,
    produced: &[ManaType],
    tapped_by: Option<PlayerId>,
    mana_choice: Option<ManaType>,
    triggered_choices: &crate::engine::casting::TriggeredManaChoices,
) {
    let triggered = triggered_by_tapping(s, source, to, produced, tapped_by);
    let player = tapped_by.unwrap_or(to);
    // Rule 104.4b: one that has itself trigger, and always will (Caged Sun as
    // a land), is a loop of mandatory actions, so the game is a draw.
    if tapped_by.is_none() && triggered.iter().any(|(id, ..)| *id == source) {
        crate::engine::sba::draw_game(s);
        return;
    }
    let mut choices = triggered_choices.mana.iter().copied();
    for (id, controller, t, index, name) in triggered {
        // Rule 605.1b: only one that could add mana is a triggered mana
        // ability; any other ("deals 1 damage to that player") triggers
        // like any ability and goes on the stack (106.12a).
        let adds = mana_added_by(&t.effect);
        if adds.is_none() {
            let doubled_by = doublers(s, id, None, None);
            let waiting = s.pending_triggers.len();
            queue(
                s,
                &name,
                id,
                controller,
                &t,
                Some(index),
                Some(Target::Object(source)),
                Some(player),
                0,
                None,
                None,
                doubled_by,
            );
            // "The mana that land produced" (106.12a).
            for p in s.pending_triggers.iter_mut().skip(waiting) {
                p.event_mana = produced.to_vec();
            }
            continue;
        }
        // Rule 603.4: the intervening "if" is checked again as it resolves
        // (one that resolved before it may have made it false).
        let mut ctx = tapping_context(id, controller, source, player, produced);
        if t.condition
            .as_ref()
            .is_some_and(|c| !condition_holds_with(s, c, &ctx))
        {
            continue;
        }
        // Rule 605.4a: "its controller may add ...": resolving at once, it
        // was decided with the activation (`DeclineTriggeredMana`).
        let effect = taking_mana(&t.effect, triggered_choices.declined.contains(&id));
        // Rules 106.1a / 605.3b: its mana is chosen as the land's mana
        // ability is activated, in the payment; any not named, the land's
        // own choice where it's one of them.
        let chosen: Vec<Option<ManaType>> = adds
            .map_or(vec![], |mana| mana_asked(s, &ctx, mana))
            .iter()
            .map(|options| {
                let allowed = |m: &ManaType| options.contains(m);
                choices
                    .next()
                    .filter(allowed)
                    .or(mana_choice.filter(allowed))
            })
            .collect();
        match adds {
            Some(ManaProduce::AnyCombination { .. }) => {
                ctx.mana_combination = chosen.into_iter().flatten().collect();
            }
            // Rule 106.12a: else a type the ability produced.
            Some(ManaProduce::AnyOfTypesProduced { .. }) => {
                ctx.mana_combination = chosen
                    .into_iter()
                    .filter_map(|m| m.or(produced.first().copied()))
                    .collect();
            }
            _ => ctx.mana_choice = chosen.first().copied().unwrap_or(mana_choice),
        }
        s.log(msg!("log-mana-ability-triggers", card = s.name_arg(id)));
        let before = ctx.mana_produced.len();
        let done = crate::engine::resolve::execute(s, &effect, &ctx);
        // An ability of a permanent caused that mana to be added too.
        if let Some(added) = done.mana_produced.get(before..).filter(|m| !m.is_empty()) {
            let to = match &effect {
                Effect::ForEachPlayer { .. } => player,
                _ => controller,
            };
            let choices = Default::default();
            made_mana(s, id, to, added, None, None, &choices);
        }
    }
    if tapped_by.is_none() {
        return;
    }
    // Rules 603.7b / 605.1b: "until end of turn, whenever [a player taps a
    // Mountain] for mana": a delayed triggered mana ability with a stated
    // duration, which triggers (and resolves at once) each time.
    let delayed: Vec<crate::state::DelayedTrigger> = s
        .delayed_triggers
        .iter()
        .filter(|d| {
            // Rule 113.7a: a permanent its mana ability's cost sacrificed, as
            // it last existed.
            matches!(&d.at, DelayedAt::TapsForManaThisTurn(taps)
            if GameState::who_ok(taps.who, player, d.controller)
                && targets::matches_now_or_last_known(
                    s,
                    &taps.what,
                    source,
                    Asker::new(d.controller, Some(d.source)),
                ))
        })
        .cloned()
        .collect();
    for d in delayed {
        let mut ctx = ResolutionContext::new(d.controller, d.source);
        ctx.roles = Roles {
            object: Some(Target::Object(source)),
            player: Some(player),
            other: None,
        };
        ctx.mana_produced = produced.to_vec();
        ctx.mana_choice = mana_choice;
        s.log(msg!(
            "log-delayed-mana-ability-triggers",
            source = crate::mechanics::face_down::name_arg(&d.source_name)
        ));
        crate::engine::resolve::execute(s, &d.effect, &ctx);
    }
}

/// Something that may add mana as permanents are tapped for mana (rule
/// 106.12a).
pub(crate) struct AddsToTapping {
    source: ObjectId,
    controller: PlayerId,
    /// Who must be the one tapping, if it says.
    who: Option<crate::ability::Who>,
    what: ObjectFilter,
    /// The type of mana the permanent must make, if it says.
    mana: Option<ManaType>,
    /// It adds to any mana ability of theirs, {T} or not.
    any_ability: bool,
    /// The most mana it adds each time ([`most_mana_added`]).
    most: Option<Vec<Option<ManaType>>>,
}

/// Whether `ability` could add to the mana of another object's mana ability
/// while something is paid for: what a spell or ability that uses the stack
/// makes happen hasn't happened then (605.3b, 605.4a: only mana abilities
/// resolve). One that gives another ability could if that one could.
fn could_add_mana(ability: &Ability) -> bool {
    use crate::card_table::mana_said;
    let (adds, produces) = mana_said(ability);
    adds && match ability {
        Ability::Triggered(t) => produces && mana_said(&t.trigger).0,
        Ability::Activated(a) => mana_said(&a.effect).1,
        Ability::Static(StaticAbility::GrantAbility { filter, ability }) => {
            mana_said(filter).0 || could_add_mana(ability)
        }
        _ => true,
    }
}

/// All that could add to the mana of a mana ability as things stand, apart
/// from the replacement effects `replacement::mana_changes` finds (106.12b);
/// `None` when something could in another way than more mana for a tapped
/// permanent.
pub(crate) fn adds_to_tapping(s: &GameState) -> Option<Vec<AddsToTapping>> {
    use crate::card_table::mana_said;
    let _layers = s.layer_session();
    let mut out = vec![];
    for o in s.static_sources() {
        for ability in s.ability_list(o.id).iter() {
            if !could_add_mana(ability) {
                continue;
            }
            let t = match ability {
                Ability::Triggered(t) => t,
                Ability::Static(StaticAbility::Replace {
                    event:
                        ProposedEvent::TappedForMana { .. } | ProposedEvent::ColoredManaAdded { .. },
                    ..
                }) => continue,
                _ => return None,
            };
            // Rule 603.2d: it may trigger additional times.
            let times = 1 + doublers(s, o.id, None, None).len();
            let Some(tapped) = t.trigger.tapped_for_mana(o.chosen_color) else {
                // One that waits for a color its source hasn't chosen adds
                // nothing (607.5a).
                t.trigger.tapped_for_mana(Some(crate::mana::Color::White))?;
                continue;
            };
            let of_chosen = matches!(
                t.effect,
                Effect::ProduceMana {
                    mana: ManaProduce::ChosenColor { .. },
                    ..
                }
            );
            let chosen = (o.chosen_color.filter(|_| of_chosen)).map(ManaType::from_color);
            let most = most_mana_added(&t.effect).map(|mut mana| {
                mana.iter_mut().for_each(|kind| *kind = kind.or(chosen));
                mana.repeat(times)
            });
            out.push(AddsToTapping {
                source: o.id,
                controller: o.controller,
                // "Causes you to add ...".
                who: tapped.by_any_ability.then_some(crate::ability::Who::You),
                what: tapped.what.clone(),
                mana: tapped.mana,
                any_ability: tapped.by_any_ability,
                most,
            });
        }
    }
    for d in &s.delayed_triggers {
        if let DelayedAt::TapsForManaThisTurn(taps) = &d.at {
            out.push(AddsToTapping {
                source: d.source,
                controller: d.controller,
                who: Some(taps.who),
                what: taps.what.clone(),
                mana: None,
                any_ability: false,
                most: most_mana_added(&d.effect),
            });
        } else if mana_said(d).0 {
            return None;
        }
    }
    let changes = |e: &crate::state::ContinuousEffect| mana_said(e).0;
    (!s.continuous_effects.iter().any(changes)).then_some(out)
}

/// The most mana these add ([`most_mana_added`]) as `player` activates a
/// mana ability of `source`, `tapped` for it or not, that makes `made` (each
/// with its type where that's known; `None` when what it makes isn't); the
/// conditions they may have aside.
pub(crate) fn most_added_to_tapping(
    s: &GameState,
    adds: &[AddsToTapping],
    player: PlayerId,
    source: ObjectId,
    tapped: bool,
    made: Option<&[Option<ManaType>]>,
) -> Option<Vec<Option<ManaType>>> {
    let could_make = |mana: ManaType| {
        made.is_none_or(|made| made.iter().any(|kind| kind.is_none_or(|k| k == mana)))
    };
    let each: Option<Vec<_>> = adds
        .iter()
        .filter(|a| {
            let asker = Asker::new(a.controller, Some(a.source));
            (tapped || a.any_ability)
                && a.who
                    .is_none_or(|who| GameState::who_ok(who, player, a.controller))
                && a.mana.is_none_or(could_make)
                && targets::matches_now_or_last_known(s, &a.what, source, asker)
        })
        .map(|a| a.most.as_deref())
        .collect();
    Some(each?.concat())
}

/// The most mana `effect` adds to one player's pool, each with its type where
/// that's known; `None` when its text doesn't say how much.
pub(crate) fn most_mana_added(effect: &Effect) -> Option<Vec<Option<ManaType>>> {
    let any = |count: u32| Some(vec![None; count as usize]);
    let fixed = |count: &crate::effect::Amount| match count {
        crate::effect::Amount::Fixed(n) => u32::try_from(*n).ok().and_then(any),
        _ => None,
    };
    match effect {
        Effect::ProduceMana { mana, .. } => match mana {
            ManaProduce::Fixed(mana) => Some(mana.iter().copied().map(Some).collect()),
            ManaProduce::Choice { count, .. } => any(*count),
            ManaProduce::OneOfTypesProduced
            | ManaProduce::ChoiceOrChosenColor { .. }
            | ManaProduce::CircledColors
            | ManaProduce::NotedType => any(1),
            ManaProduce::DifferentColors { counts, .. } => any(counts.iter().sum()),
            ManaProduce::EachColorAmong(_) => any(5),
            ManaProduce::ChosenColor { count }
            | ManaProduce::CouldProduce { count, .. }
            | ManaProduce::AnyCombination { count, .. }
            | ManaProduce::AnyOfTypesProduced { count } => fixed(count),
            _ => None,
        },
        Effect::ForEachPlayer { effect, .. } | Effect::Optional { effect } => {
            most_mana_added(effect)
        }
        Effect::If {
            then, otherwise, ..
        } => {
            let then = most_mana_added(then)?;
            let otherwise = otherwise.as_deref().map_or(any(0), most_mana_added)?;
            let either = |i: usize| match (then.get(i), otherwise.get(i)) {
                (Some(a), Some(b)) => a.filter(|_| a == b),
                (one, other) => *one.or(other)?,
            };
            let most = then.len().max(otherwise.len());
            Some((0..most).map(either).collect())
        }
        Effect::Sequence(effects) => {
            let each: Option<Vec<_>> = effects.iter().map(most_mana_added).collect();
            Some(each?.concat())
        }
        other => any(0).filter(|_| !crate::card_table::mana_said(other).1),
    }
}

/// Rule 605.1b: whether the triggered ability is a mana ability: no target,
/// triggering from an activated mana ability or from mana being added, and
/// able to add mana.
pub(crate) fn is_mana_ability(t: &TriggeredAbility) -> bool {
    fn from_mana(trigger: &Trigger) -> bool {
        match trigger {
            Trigger::TappedForMana(_)
            | Trigger::TappedForManaOfType { .. }
            | Trigger::TappedForManaOfChosenColor(_)
            | Trigger::CausesYouToAddManaOfChosenColor(_) => true,
            Trigger::On(f) => f.kind == EventKind::ManaAbilityResolved,
            Trigger::While { trigger, .. } | Trigger::During { trigger, .. } => from_mana(trigger),
            Trigger::AnyOf(list) => !list.is_empty() && list.iter().all(from_mana),
            _ => false,
        }
    }
    t.targets.is_empty() && from_mana(&t.trigger) && mana_added_by(&t.effect).is_some()
}

/// Rule 605.1b: the mana a triggered ability could add, looking into "its
/// controller adds" (`ForEachPlayer`) and sequences; `None` for one that
/// adds none, which isn't a mana ability.
fn mana_added_by(effect: &Effect) -> Option<&ManaProduce> {
    match effect {
        Effect::ForEachPlayer { effect, .. } | Effect::Optional { effect } => mana_added_by(effect),
        Effect::If {
            then, otherwise, ..
        } => std::iter::once(then)
            .chain(otherwise)
            .find_map(|e| mana_added_by(e)),
        Effect::Sequence(effects) => effects.iter().find_map(mana_added_by),
        other => other.mana_produced(),
    }
}

/// Whether `effect` says a player "may add" mana (see `taking_mana`).
pub(crate) fn may_add_mana(effect: &Effect) -> bool {
    mana_added_by(effect).is_some() && taking_mana(effect, true) != taking_mana(effect, false)
}

/// `effect` with each "may add [mana]" in it done, or not when `declined`
/// (rule 605.4a: said with the mana ability that triggers it).
fn taking_mana(effect: &Effect, declined: bool) -> Effect {
    let inner = |e: &Effect| Box::new(taking_mana(e, declined));
    match effect {
        Effect::Optional { effect } if mana_added_by(effect).is_some() => {
            if declined {
                Effect::Sequence(vec![])
            } else {
                taking_mana(effect, declined)
            }
        }
        Effect::ForEachPlayer { players, effect } => Effect::ForEachPlayer {
            players: *players,
            effect: inner(effect),
        },
        Effect::If {
            condition,
            then,
            otherwise,
        } => Effect::If {
            condition: condition.clone(),
            then: inner(then),
            otherwise: otherwise.as_deref().map(inner),
        },
        Effect::Sequence(effects) => {
            Effect::Sequence(effects.iter().map(|e| taking_mana(e, declined)).collect())
        }
        other => other.clone(),
    }
}

/// The object, the player and the other object a combat trigger is about.
type CombatHit = (Option<Target>, Option<PlayerId>, Option<Target>);

/// Rule 509.3: block and "isn't blocked" triggers, which may trigger several
/// times for one event: `None` if the trigger isn't one of these, else each
/// `(object, player, other object)` it's about. Rule 509.3f: the
/// characteristics that matter are checked now, as the creature blocks or
/// becomes blocked.
fn combat_trigger_hits(
    s: &GameState,
    id: ObjectId,
    controller: PlayerId,
    trigger: &Trigger,
    event: &GameEvent,
) -> Option<Vec<CombatHit>> {
    let matching = |filter: &crate::target::ObjectFilter, o: ObjectId| {
        targets::object_matches(s, filter, o, Asker::new(controller, Some(id)))
    };
    // "Blocks a creature with lesser power": the filter on the other creature
    // may refer to the one it blocks or is blocked by, `TriggeringOther`.
    let matching_other = |filter: &crate::target::ObjectFilter, o: ObjectId, it: ObjectId| {
        let mut ctx = ResolutionContext::new(controller, id);
        ctx.roles = Roles {
            object: Some(Target::Object(o)),
            player: None,
            other: Some(Target::Object(it)),
        };
        targets::object_matches(s, filter, o, Asker::of(&ctx))
    };
    let obj = |o: ObjectId| Some(Target::Object(o));
    let mut hits = vec![];
    match (trigger, event) {
        (
            Trigger::Blocks {
                what,
                each_creature,
                blocked,
            },
            GameEvent::Blocks {
                blocks, declared, ..
            },
        ) => {
            // Rule 509.4: a creature put onto the battlefield blocking never
            // "blocked".
            if !declared {
                return Some(hits);
            }
            let mut seen = vec![];
            for (blocker, attacker) in blocks {
                if !matching(what, *blocker) {
                    continue;
                }
                // Rules 509.3b / 509.3f: "blocks a creature with [quality]":
                // the attacker as it is now, as it's blocked.
                if blocked
                    .as_ref()
                    .is_some_and(|f| !matching_other(f, *attacker, *blocker))
                {
                    continue;
                }
                if *each_creature {
                    // Rule 509.3b: once for each creature it blocks.
                    hits.push((obj(*attacker), None, obj(*blocker)));
                } else if !seen.contains(blocker) {
                    // Rule 509.3a: once, however many it blocks.
                    seen.push(*blocker);
                    hits.push((obj(*blocker), None, None));
                }
            }
        }
        (
            Trigger::BecomesBlocked {
                what,
                each_creature,
                by,
            },
            GameEvent::Blocks {
                blocks,
                newly_blocked,
                ..
            },
        ) => {
            // Rules 509.3d / 509.3f: "blocked by a [quality] creature": the
            // blocker as it is now, as it blocks.
            let by_ok = |blocker: ObjectId, attacker: ObjectId| {
                by.as_ref()
                    .is_none_or(|f| matching_other(f, blocker, attacker))
            };
            if *each_creature {
                // Rule 509.3d: once for each creature blocking it, including
                // one put onto the battlefield blocking it.
                for (blocker, attacker) in blocks {
                    if matching(what, *attacker) && by_ok(*blocker, *attacker) {
                        hits.push((obj(*blocker), None, obj(*attacker)));
                    }
                }
            } else if by.is_some() {
                // "Becomes blocked by one or more [quality] creatures": once
                // for the attacker, if any of its new blockers matches.
                let mut seen = vec![];
                for (blocker, attacker) in blocks {
                    if !seen.contains(attacker)
                        && matching(what, *attacker)
                        && by_ok(*blocker, *attacker)
                    {
                        seen.push(*attacker);
                        hits.push((obj(*attacker), None, None));
                    }
                }
            } else {
                // Rule 509.3c: once, if it was an unblocked creature.
                for attacker in newly_blocked {
                    if matching(what, *attacker) {
                        hits.push((obj(*attacker), None, None));
                    }
                }
            }
        }
        (Trigger::AttacksPlayerAlone(what), GameEvent::Attacked { attackers, .. }) => {
            // Rule 506.6: the only creature declared attacking that player.
            for attacker in attackers {
                let Some(AttackTarget::Player(p)) = s.object(*attacker).and_then(|o| o.attacking)
                else {
                    continue;
                };
                let alone = attackers.iter().all(|a| {
                    a == attacker
                        || s.object(*a).and_then(|o| o.attacking) != Some(AttackTarget::Player(p))
                });
                if alone && matching(what, *attacker) {
                    hits.push((obj(*attacker), Some(p), None));
                }
            }
        }
        (
            Trigger::AttacksPlayer { attacker, defender },
            GameEvent::Attacked {
                player, attackers, ..
            },
        ) => {
            if !GameState::who_ok(attacker.for_source(s, id), *player, controller) {
                return Some(hits);
            }
            // Rules 508.3b / 508.3e: once for each player attacked.
            let mut attacked: Vec<PlayerId> = vec![];
            for a in attackers {
                if let Some(AttackTarget::Player(p)) = s.object(*a).and_then(|o| o.attacking)
                    && !attacked.contains(&p)
                {
                    attacked.push(p);
                }
            }
            // Rule 303.4e: "enchanted player" is whom the source enchants.
            let defender = defender.for_source(s, id);
            for p in attacked {
                if GameState::who_ok(defender, p, controller) {
                    hits.push((None, Some(p), None));
                }
            }
        }
        (
            Trigger::BlocksAtLeast { what, n },
            GameEvent::Blocks {
                blocks, declared, ..
            },
        ) => {
            if !declared {
                return Some(hits);
            }
            let mut seen = vec![];
            for (blocker, _) in blocks {
                if seen.contains(blocker) {
                    continue;
                }
                seen.push(*blocker);
                let count = blocks.iter().filter(|(b, _)| b == blocker).count() as u32;
                if count >= *n && matching(what, *blocker) {
                    hits.push((obj(*blocker), None, None));
                }
            }
        }
        (Trigger::AttacksAndIsntBlocked(what), GameEvent::Unblocked { attackers }) => {
            for attacker in attackers {
                if matching(what, *attacker) {
                    let defender = crate::engine::resolve::defending_player(s, *attacker);
                    hits.push((obj(*attacker), defender, None));
                }
            }
        }
        _ => return None,
    }
    Some(hits)
}

/// "That player controls": resolves the triggering player into the
/// ability's target filters (rule 603.3d: targets are chosen as the ability
/// is put on the stack, so the filter is fixed then).
/// The target specs of a trigger being put on the stack. Rules 603.3d /
/// 601.2c / 115.1: when another player chooses the targets, "you" and "an
/// opponent" in them still mean the ability's controller and that
/// player's opponents (its requirements are judged for its controller, as
/// they are again as it resolves, 608.2b); only the choice is the other
/// player's.
fn trigger_specs(s: &GameState, trigger: &PendingTrigger) -> Vec<TargetSpec> {
    TargetSpec::open_places(resolve_specs(s, &trigger.targets, trigger), |spec| {
        s.legal_targets_for(
            spec,
            trigger.controller,
            Some(trigger.source),
            TargetedBy::TriggeredAbility,
        )
        .len()
    })
}

/// `specs` (the trigger's own, or one mode's) with what they say about the
/// trigger event fixed as the ability is put on the stack (rules 603.3d,
/// 608.2h): "that player controls", "other than that creature", "with the
/// same name as that spell", "where X is the damage dealt".
fn resolve_specs(s: &GameState, specs: &[TargetSpec], trigger: &PendingTrigger) -> Vec<TargetSpec> {
    let mut ctx = ResolutionContext::new(trigger.controller, trigger.source);
    ctx.roles = trigger.roles();
    // Rule 107.3m: with none of its own, X is its source's.
    ctx.x = match trigger.x {
        0 => s.object(trigger.source).map_or(0, |o| o.x),
        x => x,
    };
    ctx.call(Name::GROUP, Outcome::of(trigger.group_objects.clone()));
    ctx.last_moved = trigger.group_objects.clone();
    ctx.event_amount = trigger.event_amount;
    ctx.capture(s, &specs.to_vec())
}

/// Rules 700.2b / 115.3: of the modes `available` for the first pending
/// trigger, those that can be chosen when "each mode must target a different
/// player" (`TargetSpec::each_different`): with the modes chosen so far, and
/// as many more as the ability must have, there's a different target for
/// each.
fn modes_with_different_targets(
    s: &GameState,
    trigger: &PendingTrigger,
    available: Vec<usize>,
) -> Vec<usize> {
    let targets_of = |mode: usize| -> Vec<Vec<Target>> {
        resolve_specs(s, &trigger.modes[mode].targets, trigger)
            .iter()
            .filter(|spec| spec.each_different && !spec.optional && !spec.if_able)
            .map(|spec| {
                targets::all_legal_targets(
                    s,
                    spec,
                    trigger.controller,
                    Some(trigger.source),
                    TargetedBy::TriggeredAbility,
                )
                .collect()
            })
            .collect()
    };
    let apart: Vec<Vec<Vec<Target>>> = (0..trigger.modes.len()).map(targets_of).collect();
    if apart.iter().all(Vec::is_empty) {
        return available;
    }
    /// Whether each of `specs` can have a target of its own, none in `taken`.
    fn assignable(specs: &[&Vec<Target>], taken: &mut Vec<Target>) -> bool {
        let Some((first, rest)) = specs.split_first() else {
            return true;
        };
        first.iter().any(|t| {
            if taken.contains(t) {
                return false;
            }
            taken.push(*t);
            let ok = assignable(rest, taken);
            taken.pop();
            ok
        })
    }
    /// Whether `chosen` can be the ability's modes, with others of
    /// `available` added until there are `least`.
    fn completable(
        apart: &[Vec<Vec<Target>>],
        available: &[usize],
        chosen: &[usize],
        least: usize,
    ) -> bool {
        let specs: Vec<&Vec<Target>> = chosen.iter().flat_map(|m| &apart[*m]).collect();
        assignable(&specs, &mut vec![])
            && (chosen.len() >= least
                || available.iter().any(|m| {
                    !chosen.contains(m)
                        && completable(apart, available, &[chosen, &[*m]].concat(), least)
                }))
    }
    let least = if trigger.modes_up_to {
        trigger.modes_min
    } else {
        trigger.modes_choose
    } as usize;
    available
        .iter()
        .copied()
        .filter(|m| {
            let chosen = [trigger.modes_chosen.as_slice(), &[*m]].concat();
            completable(&apart, &available, &chosen, least)
        })
        .collect()
}

/// Rule 603.3: puts pending triggers on the stack. Stops on a trigger that
/// needs a mode or targets, leaving a decision for its controller; the rest
/// follow once it is answered.
///
/// Rules 603.3b / 101.4: the active player puts all of theirs on the stack
/// first, then the nonactive player, each in any order they choose. The
/// engine takes no input for that order. Within one player's group the
/// default is the order they triggered: events in the order they happened,
/// and for one event, permanents in the order they came onto the
/// battlefield (their order in `GameState::battlefield`), then the command
/// zone, then graveyards, then the object that just left. The sort is
/// stable, so that order survives the APNAP grouping. Each group of two or
/// more shares a `trigger_batch` number (see `StackEntry::trigger_batch`).
pub(crate) fn put_on_stack(s: &mut GameState) {
    // Rule 603.2c: the group of events that may have held some is over.
    release_held(s);
    let order = s.apnap_order();
    s.pending_triggers.sort_by_key(|t| {
        order
            .iter()
            .position(|p| *p == t.controller)
            .unwrap_or(usize::MAX)
    });
    assign_batches(s);
    put_pending_on_stack(s);
    if s.pending_triggers.is_empty() {
        drop_single_entry_batches(s);
    }
}

/// Rule 603.3b: the triggers waiting to go on the stack that one player
/// controls are put there at the same time; groups of two or more get a
/// fresh batch number. Triggers already in a batch (their group is partly
/// on the stack, waiting on a choice) keep theirs.
fn assign_batches(s: &mut GameState) {
    let mut next = next_batch_number(s);
    let players: Vec<PlayerId> = s.apnap_order();
    for player in players {
        let fresh = |t: &PendingTrigger| t.controller == player && t.batch.is_none();
        if s.pending_triggers.iter().filter(|t| fresh(t)).count() < 2 {
            continue;
        }
        for t in s.pending_triggers.iter_mut().filter(|t| fresh(t)) {
            t.batch = Some(next);
        }
        next += 1;
    }
}

/// A batch number no stack entry or waiting trigger uses yet.
pub(crate) fn next_batch_number(s: &GameState) -> u32 {
    s.stack
        .iter()
        .filter_map(|e| e.trigger_batch)
        .chain(s.pending_triggers.iter().filter_map(|t| t.batch))
        .max()
        .map_or(0, |b| b + 1)
}

/// A batch whose other members were removed (no legal targets, no modes
/// left) is no longer a group that can be reordered.
fn drop_single_entry_batches(s: &mut GameState) {
    let batches: Vec<u32> = s.stack.iter().filter_map(|e| e.trigger_batch).collect();
    for entry in &mut s.stack {
        if let Some(b) = entry.trigger_batch
            && batches.iter().filter(|x| **x == b).count() < 2
        {
            entry.trigger_batch = None;
        }
    }
}

/// Clears the batch markers left by the previous `apply` (see
/// `StackEntry::trigger_batch`): once a new action is taken, the triggers
/// already on the stack can no longer be reordered. Markers stay while
/// triggers are still waiting to be put on the stack, since their batch
/// isn't complete yet.
pub(crate) fn clear_batch_markers(s: &mut GameState) {
    if !s.pending_triggers.is_empty() {
        return;
    }
    for entry in &mut s.stack {
        entry.trigger_batch = None;
    }
}

fn put_pending_on_stack(s: &mut GameState) {
    // Rule 603.3: each pending trigger becomes an object on the stack.
    while let Some(trigger) = s.pending_triggers.first().cloned() {
        // Rule 603.3c / 700.2: a modal triggered ability's mode is chosen now,
        // before its targets (101.4c: several choices in the order the rules
        // give).
        if !trigger.modes.is_empty() {
            // Rule 700.2d: "choose [up to] X": X is determined now.
            if let Some(x) = trigger.modes_choose_amount.clone() {
                let mut ctx = ResolutionContext::new(trigger.controller, trigger.source);
                ctx.x = trigger.x;
                // "Where X is the number of times you chose a mode for that
                // spell" (no target is chosen yet).
                ctx.roles = trigger.roles();
                ctx.ride_along = trigger.preset_targets.len();
                ctx.targets = trigger.preset_targets.iter().copied().map(Some).collect();
                ctx.event_amount = trigger.event_amount;
                let n = crate::engine::resolve::amount(s, &ctx, &x).max(0) as u32;
                let t = &mut s.pending_triggers[0];
                t.modes_choose_amount = None;
                t.modes_choose = n;
                if n == 0 {
                    // Rule 700.2b: no mode is chosen, so it's removed.
                    let trigger = s.pending_triggers.remove(0);
                    s.log(msg!(
                        "log-ability-removed-no-modes-chosen",
                        source = crate::mechanics::face_down::name_arg(&trigger.source_name)
                    ));
                }
                continue;
            }
            let chosen = s
                .object(trigger.source)
                .map(|o| {
                    if trigger.modes_once_each_turn {
                        o.chosen_modes_this_turn.clone()
                    } else {
                        o.chosen_modes.clone()
                    }
                })
                .unwrap_or_default();
            // Rule 700.2b: a mode whose targets can't be chosen can't be
            // chosen; 700.2d: nor, when several are chosen, one already
            // chosen.
            let available: Vec<usize> = (0..trigger.modes.len())
                .filter(|m| {
                    !((trigger.modes_once || trigger.modes_once_each_turn) && chosen.contains(m))
                })
                .filter(|m| !trigger.modes_chosen.contains(m))
                .filter(|m| {
                    resolve_specs(s, &trigger.modes[*m].targets, &trigger)
                        .iter()
                        .filter(|spec| !spec.optional && !spec.if_able)
                        .all(|spec| {
                            targets::any_legal_target(
                                s,
                                spec,
                                trigger.controller,
                                Some(trigger.source),
                                TargetedBy::TriggeredAbility,
                            )
                        })
                })
                .collect();
            let available = modes_with_different_targets(s, &trigger, available);
            // Rule 700.2d: the modes chosen so far are all there are to
            // choose.
            if available.is_empty() && !trigger.modes_chosen.is_empty() {
                combine_chosen_modes(&mut s.pending_triggers[0]);
                continue;
            }
            if available.is_empty() {
                // Rule 700.2c: no mode can be chosen, the ability is removed.
                s.pending_triggers.remove(0);
                s.log(msg!(
                    "log-ability-removed-no-modes-left",
                    source = crate::mechanics::face_down::name_arg(&trigger.source_name)
                ));
                continue;
            }
            // "Choose one at random": its controller chooses, by chance
            // (state.rng), among the modes that can be chosen (700.2b).
            if trigger.modes_at_random {
                let pick = available[s.rng.below(available.len() as u64) as usize];
                let player = trigger.controller;
                // Rule 700.17: at random or not, they chose a mode.
                let first = trigger.modes_chosen.is_empty();
                let source = trigger.source;
                apply_mode(s, pick);
                if first {
                    crate::mechanics::dilemma::face(s, player, source);
                }
                let what = RandomChoice::Modes;
                fire(s, GameEvent::ChoseAtRandom { player, what });
                continue;
            }
            s.pending = Some(Decision::TriggerMode {
                player: trigger.controller,
                source_name: trigger.source_name.clone(),
                available,
                // Rule 700.2d: "one or both": stopping only once the
                // minimum is chosen. Rule 700.2: "you may choose N" (the
                // minimum is all N): none, before any is chosen.
                choose_none: (trigger.modes_up_to
                    && (trigger.modes_chosen.len() >= trigger.modes_min as usize
                        || (trigger.modes_chosen.is_empty()
                            && trigger.modes_min > 0
                            && trigger.modes_min == trigger.modes_choose)))
                    .then_some(trigger.modes.len()),
            });
            if !decide(s) {
                return;
            }
            continue;
        }
        let specs = trigger_specs(s, &trigger);
        if specs.is_empty() {
            let trigger = s.pending_triggers.remove(0);
            push(s, trigger, specs, vec![]);
            continue;
        }
        // Rules 603.3d / 115.1: judged for the ability's controller,
        // whoever chooses.
        let controller = trigger.controller;
        let legal = |spec: &TargetSpec| {
            targets::any_legal_target(
                s,
                spec,
                controller,
                Some(trigger.source),
                TargetedBy::TriggeredAbility,
            )
        };
        // Rule 601.2c: how many, with the ability's X and the event's amount.
        let mut ctx = ResolutionContext::new(controller, trigger.source);
        ctx.x = trigger.x;
        ctx.event_amount = trigger.event_amount;
        // How much, unless it's told by the targets.
        let none = |n: &crate::effect::Amount| {
            !targets::refers_to_targets(n) && crate::engine::resolve::amount(s, &ctx, n) <= 0
        };
        // Rule 601.2d: each target gets at least one of what's divided, so
        // nothing divided has no target.
        let divides_none = |spec: &TargetSpec| spec.divided_total().is_some_and(|n| none(&n));
        if !targets::enough_legal_targets(s, &specs, &ctx, TargetedBy::TriggeredAbility)
            || specs
                .iter()
                .any(|spec| !spec.optional && divides_none(spec))
        {
            // Rule 603.3d: a required target has no legal choice, so the
            // ability is removed from the stack.
            let trigger = s.pending_triggers.remove(0);
            s.log(msg!(
                "log-ability-removed-no-targets",
                source = crate::mechanics::face_down::name_arg(&trigger.source_name)
            ));
            continue;
        }
        // "Up to X target creatures" with X 0 (rule 601.2c).
        let takes_none =
            |spec: &TargetSpec| spec.max_count.as_ref().is_some_and(none) || divides_none(spec);
        if !specs.iter().any(|spec| !takes_none(spec) && legal(spec)) {
            // "Up to N targets" with nothing to choose: it goes on the stack
            // targeting nothing (rule 115.6).
            let trigger = s.pending_triggers.remove(0);
            push(s, trigger, specs, vec![]);
            continue;
        }
        // Rule 603.3d: targets chosen at random are picked as it's put on
        // the stack; nobody chooses.
        if specs.iter().any(|spec| spec.at_random) {
            let source = Some(trigger.source);
            let picked = targets::pick_random_targets(
                s,
                &specs,
                &[],
                controller,
                source,
                TargetedBy::TriggeredAbility,
            )
            .ok()
            .flatten()
            .unwrap_or_default();
            let trigger = s.pending_triggers.remove(0);
            let any = !picked.is_empty();
            push(s, trigger, specs, picked);
            if any {
                let (player, what) = (controller, RandomChoice::Targets);
                fire(s, GameEvent::ChoseAtRandom { player, what });
            }
            continue;
        }
        s.pending = Some(Decision::TriggerTargets {
            // Rule 603.3d: another player the ability names chooses.
            player: trigger.target_chooser.unwrap_or(controller),
            source_name: trigger.source_name.clone(),
            specs,
            spell: None,
        });
        if !decide(s) {
            return;
        }
    }
}

/// Rule 400.7: the object a triggered ability's source is as the ability
/// is put on the stack ("this" for its effect): the source itself, or the
/// new object it became by moving. Rule 400.7e: an ability that triggered
/// on the source's own move finds it in the zone it moved to, if public;
/// rules 400.7f / 603.6e: an Aura's ability triggering on the enchanted
/// permanent leaving finds the Aura only in its owner's graveyard. Any
/// other new object is one the ability doesn't find: "this" stays the
/// source's former id, which names nothing any more.
fn source_found(s: &GameState, trigger: &PendingTrigger) -> Option<ObjectId> {
    let known = trigger.source_found;
    let Some(found) = s.current_id(known.unwrap_or(trigger.source)) else {
        return known;
    };
    if found == known.unwrap_or(trigger.source) {
        return Some(found);
    }
    let obj = s.object(found)?;
    let is_it = |o: ObjectId| o == found || obj.came_from(o);
    let moved_itself = matches!(trigger.triggering, Some(Target::Object(o)) if is_it(o))
        || trigger.group_objects.iter().any(|o| is_it(*o));
    let public = matches!(
        obj.zone,
        Zone::Battlefield | Zone::Graveyard(_) | Zone::Stack | Zone::Exile | Zone::Command
    );
    // Rule 400.7f: the ability triggered on a permanent leaving the
    // battlefield: its event names the new object that permanent became,
    // which last existed there under another id.
    let left = matches!(
        trigger.triggering,
        Some(Target::Object(o)) if s
            .last_known
            .get(&o)
            .is_some_and(|was| was.is_on_battlefield() && was.id != o)
    );
    let is_aura = obj.card.subtypes.iter().any(|t| t == "Aura");
    // A source that wasn't a permanent (a spell whose delayed trigger names
    // the card, a card discarded from a hand) is found where it was put.
    let was_permanent = s
        .last_known
        .get(&trigger.source)
        .is_some_and(|was| was.is_on_battlefield());
    let in_owners_graveyard = obj.zone == Zone::Graveyard(obj.owner)
        && if was_permanent {
            is_aura && left
        } else {
            known.is_none()
        };
    Some(if (moved_itself && public) || in_owners_graveyard {
        found
    } else {
        known.unwrap_or(trigger.source)
    })
}

/// Rules 400.7 / 603.7c / 603.12: what "this" denotes, for a delayed or
/// reflexive triggered ability the resolving ability `ctx` creates now: the
/// object the resolving ability's own "this" is (for "when this dies, return
/// it at the beginning of the next end step", the card in the graveyard), or
/// the one its effect moved that to (400.7j). `None` for a spell, whose card
/// is still to be put into its owner's graveyard.
pub(crate) fn this_when_created(s: &GameState, ctx: &ResolutionContext) -> Option<ObjectId> {
    if ctx.spell {
        return None;
    }
    let this = ctx.this_found?;
    let moved = s.current_id(this).filter(|id| {
        ctx.last_moved.contains(id)
            || ctx.last_sacrificed == Some(*id)
            || ctx
                .known
                .iter()
                .any(|(_, o)| o.moved && o.objects.contains(id))
    });
    Some(moved.unwrap_or(this))
}

fn push(
    s: &mut GameState,
    trigger: PendingTrigger,
    mut specs: Vec<TargetSpec>,
    targets: Vec<Target>,
) {
    let found = source_found(s, &trigger);
    let kicked = s.object(trigger.source).map_or(0, |o| o.kickers_paid());
    s.log(msg!(
        "log-ability-on-stack",
        source = crate::mechanics::face_down::name_arg(&trigger.source_name)
    ));
    // Rule 603.6: the ability looks for what triggered it in the zone it
    // moved to.
    let roles = trigger.roles();
    // Rule 603.7c: a delayed or reflexive ability refers to its creator's
    // targets, after its own.
    let extra_targets = trigger.preset_targets;
    let ability_id = match trigger.ability_id {
        Some(id) => id,
        None => s.new_stack_ability_id(),
    };
    // Rule 603.2c: the objects a "one or more" ability triggered on are
    // "them" to its effect.
    let effect = if trigger.group_objects.is_empty() {
        trigger.effect
    } else {
        Effect::Sequence(vec![
            Effect::Known(vec![(
                Name::GROUP,
                Outcome::of(trigger.group_objects.clone()),
            )]),
            Effect::LastMovedAre(trigger.group_objects),
            trigger.effect,
        ])
    };
    targets::hold_attached(s, &mut specs, trigger.source);
    s.stack.push(StackEntry {
        // Rule 701.27g: its source as it is now (or, for a delayed trigger,
        // was when that was created).
        source_transformations: trigger.source_transformations.or_else(|| {
            s.object(trigger.source)
                .filter(|o| o.is_on_battlefield())
                .map(|o| o.transformations)
        }),
        // Rule 201.5a: the granter its text names.
        granted_by: trigger.granted_by,
        source_found: found,
        controller: trigger.controller,
        source: StackSource::Ability {
            source: trigger.source,
            source_name: trigger.source_name,
            effect: Box::new(effect),
        },
        target_specs: specs,
        targets: targets.clone(),
        extra_targets,
        roles,
        x: trigger.x,
        kicked,
        mode: None,
        modes: vec![],
        event_amount: trigger.event_amount,
        event_excess: trigger.event_excess,
        event_mana: trigger.event_mana.clone(),
        event_counters: trigger.event_counters.clone(),
        votes: trigger.votes,
        flashback: false,
        sacrificed_for_cost: paid_to_cast(s, trigger.source),
        ability_index: trigger.ability_index,
        ability_identity: trigger.ability_identity,
        text: trigger.text,
        created_by: trigger.created_by,
        trigger_batch: trigger.batch,
        ability_id: Some(ability_id),
        triggered: true,
        loyalty: false,
        mana_spent: vec![],
        mana_spent_snow: vec![],
        mana_spent_sources: vec![],
        cant_be_copied: false,
        backup: trigger.backup,
        triggering_targets: trigger.triggering_targets,
        durations_begun: Vec::new(),
    });
    // Rule 702.21a: "becomes the target of a spell or ability".
    fire_became_targets(s, &targets, ability_id, trigger.controller, true, &[]);
    fire_targets_chosen(s, &targets, ability_id, trigger.controller, None, &[]);
    fire_put_on_stack(s, ability_id);
    // Rule 700.13: putting on the stack a triggered ability that targets an
    // opponent or what they control is a crime.
    crate::mechanics::crime::commit(s, trigger.controller, ability_id, &targets);
}

/// Rule 115.1: each object or player in `targets` becomes a target of the
/// spell or ability `by` (controlled by `player`; `by_ability` for an
/// activated or triggered ability): one event each, however many of its
/// instances of the word "target" chose it (601.2c), so "whenever [this]
/// becomes the target of" triggers once (ward 702.21a, valiant).
/// `left`: the permanents that left the battlefield to pay its costs
/// ([`fire_as_targets_were_chosen`]).
pub(crate) fn fire_became_targets(
    s: &mut GameState,
    targets: &[Target],
    by: ObjectId,
    player: PlayerId,
    by_ability: bool,
    left: &Departures,
) {
    let mut seen: Vec<Target> = vec![];
    for target in targets {
        if seen.contains(target) {
            continue;
        }
        seen.push(*target);
        if let Some(mut event) = GameEvent::became_target(*target, by, player, by_ability) {
            // Rule 702.165a: what a backup ability (on the stack now) targets
            // becomes the target of a backup ability.
            if let GameEvent::Targeted { by_backup, .. } = &mut event {
                *by_backup = s.stack.iter().any(|e| e.backup && e.ability_id == Some(by));
            }
            // Rule 602.1: an activated ability (or a copy of one, 707.10).
            if let GameEvent::Targeted { by_activated, .. }
            | GameEvent::PlayerTargeted { by_activated, .. } = &mut event
            {
                *by_activated = s.stack.iter().any(|e| {
                    e.ability_id == Some(by) && e.targeted_by() == TargetedBy::ActivatedAbility
                });
            }
            // Rule 115.1: whose creature it was then (or as it last existed,
            // if it left to pay the cost: 608.2h).
            if let GameEvent::Targeted {
                object,
                creature_of,
                ..
            } = &mut event
            {
                *creature_of = targets::matches_now_or_last_known(
                    s,
                    &ObjectFilter::creature(),
                    *object,
                    Asker::new(player, None),
                )
                .then(|| s.last_known_object(*object).map(|o| o.controller))
                .flatten();
            }
            // Rule 113.7a: the targeting ability's source.
            if let GameEvent::Targeted { ability_source, .. }
            | GameEvent::PlayerTargeted { ability_source, .. } = &mut event
                && by_ability
            {
                *ability_source = s
                    .stack
                    .iter()
                    .find(|e| e.ability_id == Some(by))
                    .map(|e| e.source_object())
                    .filter(|src| *src != ObjectId::NONE);
            }
            if let GameEvent::PlayerTargeted {
                target,
                ability_source: Some(src),
                ..
            } = &event
            {
                remember_targeted(s, *src, *target);
            }
            fire_as_targets_were_chosen(s, event, left);
        }
    }
}

/// Permanents that left the battlefield, each with its last known
/// information.
pub(crate) type Departures = [(ObjectId, std::sync::Arc<crate::event::LastKnown>)];

/// Fires `event`, which happened as targets were chosen (rule 601.2c): before
/// costs were paid (601.2h), so the abilities of the permanents that have
/// `left` the battlefield to pay them trigger too, as they last existed (a
/// creature sacrificed for the very spell that targets it became its target).
fn fire_as_targets_were_chosen(s: &mut GameState, event: GameEvent, left: &Departures) {
    if left.is_empty() {
        fire(s, event);
        return;
    }
    fire(s, event.clone());
    for (object, last_known) in left {
        let mut hits = vec![];
        s.with_layers(|| {
            collect_hits(
                s,
                (
                    *object,
                    last_known.card.name.as_str(),
                    last_known.controller,
                ),
                &last_known.card.abilities,
                &event,
                crate::ability::FunctionsIn::Battlefield,
                &mut hits,
            );
        });
        for h in hits {
            let doubled_by = doublers(s, h.source, Some(&event), Some(last_known));
            queue(
                s,
                &h.name,
                h.source,
                h.controller,
                &h.ability,
                h.index,
                h.triggering,
                h.player,
                h.amount,
                h.related,
                Some(&event),
                doubled_by,
            );
        }
    }
}

/// Rule 607.2: `player` became the target of an ability of `source`, which
/// another ability of it may call "that player" (`PlayerRef::LastTargeted`),
/// also when it has left the battlefield since (608.2h).
fn remember_targeted(s: &mut GameState, source: ObjectId, player: PlayerId) {
    let asks = |o: &crate::object::GameObject| {
        let mut asks = false;
        crate::walk::each_player(&mut o.card.abilities.to_vec(), &mut |p| {
            asks |= *p == crate::effect::PlayerRef::LastTargeted;
        });
        asks
    };
    if let Some(o) = s.object_mut(source).filter(|o| asks(o)) {
        o.last_targeted = Some(player);
    }
    if let Some(o) = s.last_known.get_mut(&source).filter(|o| asks(o)) {
        o.last_targeted = Some(player);
    }
}

/// Rules 601.2a / 602.2a / 603.3 / 707.10: the spell or ability `entry` was
/// just put onto the stack, its targets chosen: an event if it has a single
/// target (`GameEvent::PutOnStackWithOneTarget`).
pub(crate) fn fire_put_on_stack(s: &mut GameState, entry: ObjectId) {
    let Some(e) = targets::stack_entry(s, entry) else {
        return;
    };
    if targets::has_single_target(&e.target_specs, &e.targets) {
        let player = e.controller;
        fire(s, GameEvent::PutOnStackWithOneTarget { entry, player });
    }
}

/// Rules 115.1 / 601.2c / 115.7: `player` chose `targets` for the spell or
/// ability `by` on the stack, or changed its targets to them as the spell or
/// ability of `changed_by` resolved (`GameEvent::TargetsChosen`). Nobody
/// chose targets chosen at random. `left`: as for [`fire_became_targets`].
pub(crate) fn fire_targets_chosen(
    s: &mut GameState,
    targets: &[Target],
    by: ObjectId,
    player: PlayerId,
    changed_by: Option<ObjectId>,
    left: &Departures,
) {
    let at_random = s
        .stack
        .iter()
        .find(|e| e.ability_id == Some(by) || (e.is_spell() && e.source_object() == by))
        .is_some_and(|e| e.target_specs.iter().any(|spec| spec.at_random));
    if targets.iter().all(|t| *t == Target::Unchosen) || (at_random && changed_by.is_none()) {
        return;
    }
    let event = GameEvent::TargetsChosen {
        by,
        player,
        changed_by,
    };
    fire_as_targets_were_chosen(s, event, left);
}

/// Rule 700.2d: a triggered ability with several modes chosen does each
/// chosen mode, each seeing its own targets (announced together); rule
/// 608.2c: in the order written, whatever order they were chosen in.
fn combine_chosen_modes(trigger: &mut PendingTrigger) {
    let mut effects = vec![];
    let mut specs = vec![];
    let mut chosen = std::mem::take(&mut trigger.modes_chosen);
    chosen.sort_unstable();
    let last = chosen.len().saturating_sub(1);
    for (i, m) in chosen.into_iter().enumerate() {
        let mode = &trigger.modes[m];
        let mut mode_specs = mode.targets.clone();
        // Each mode's targets are a new instance of the word "target".
        if let Some(first) = mode_specs.first_mut() {
            first.separate_word = true;
        }
        // Rule 603.3c: references to the mode's earlier targets follow them.
        for spec in &mut mode_specs {
            spec.shift_target_indices(specs.len());
        }
        // Rule 601.2c: the last mode's variable number of targets are all
        // the targets left.
        let len = if i == last {
            usize::MAX
        } else {
            mode_specs.len()
        };
        effects.push(Effect::TargetWindow(Some((specs.len(), len))));
        effects.push(mode.effect.clone());
        effects.push(Effect::TargetWindow(None));
        specs.extend(mode_specs);
    }
    trigger.effect = Effect::Sequence(effects);
    trigger.targets = specs;
    trigger.modes = vec![];
}

/// Rule 603.3c: the controller chose the mode of a modal triggered ability.
pub(crate) fn choose_mode(
    s: &mut GameState,
    player: PlayerId,
    option: usize,
) -> Result<(), InvalidAction> {
    let Some(Decision::TriggerMode {
        available,
        choose_none,
        ..
    }) = s.pending.clone()
    else {
        return Err(InvalidAction::NoDecisionPending);
    };
    // Rule 700.2b: "choose up to ...": no (more) modes.
    if choose_none == Some(option)
        && let Some(trigger) = s.pending_triggers.first()
    {
        if trigger.controller != player {
            return Err(InvalidAction::WrongPlayer {
                player,
                expected: trigger.controller,
            });
        }
        if trigger.modes_chosen.is_empty() {
            let trigger = s.pending_triggers.remove(0);
            s.log(msg!(
                "log-ability-removed-no-mode-chosen",
                source = crate::mechanics::face_down::name_arg(&trigger.source_name)
            ));
        } else {
            combine_chosen_modes(&mut s.pending_triggers[0]);
        }
        s.pending = None;
        return Ok(());
    }
    if !available.contains(&option) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-choose-mode-of",
                options = crate::queries::describe::options_list(&available)
            ),
        });
    }
    let Some(trigger) = s.pending_triggers.first() else {
        return Err(InvalidAction::NoDecisionPending);
    };
    if trigger.controller != player {
        return Err(InvalidAction::WrongPlayer {
            player,
            expected: trigger.controller,
        });
    }
    // Rule 700.17: choosing its first mode is facing a dilemma (once for
    // the ability, however many modes follow).
    let dilemma = trigger.modes_chosen.is_empty().then_some(trigger.source);
    apply_mode(s, option);
    s.pending = None;
    if let Some(source) = dilemma {
        crate::mechanics::dilemma::face(s, player, source);
    }
    Ok(())
}

/// Rule 700.2b: `option` is chosen as the mode of the first trigger
/// waiting to be put on the stack.
fn apply_mode(s: &mut GameState, option: usize) {
    let Some(trigger) = s.pending_triggers.first_mut() else {
        return;
    };
    let (source, once, this_turn) = (
        trigger.source,
        trigger.modes_once,
        trigger.modes_once_each_turn,
    );
    if trigger.modes_choose > 1 {
        // Rule 700.2d: one of several modes; once all are chosen, the
        // ability does each in the order chosen.
        trigger.modes_chosen.push(option);
        if trigger.modes_chosen.len() >= trigger.modes_choose as usize {
            combine_chosen_modes(trigger);
        }
    } else {
        let mode = trigger.modes[option].clone();
        trigger.effect = mode.effect;
        trigger.targets = mode.targets;
        trigger.modes = vec![];
    }
    if once && let Some(obj) = s.object_mut(source) {
        // Rule 700.2c: this mode can't be chosen again.
        obj.chosen_modes.push(option);
    }
    if this_turn && let Some(obj) = s.object_mut(source) {
        // Rule 700.2: nor again this turn.
        obj.chosen_modes_this_turn.push(option);
    }
}

pub(crate) fn choose_targets(
    s: &mut GameState,
    _chooser: PlayerId,
    targets: Vec<Target>,
) -> Result<(), InvalidAction> {
    let trigger = s
        .pending_triggers
        .first()
        .cloned()
        .ok_or(InvalidAction::NoDecisionPending)?;
    let specs = trigger_specs(s, &trigger);
    // Rules 603.3d / 115.1: whoever chooses, the requirements are the
    // ability's, judged for its controller.
    let controller = trigger.controller;
    targets::validate_targets(
        s,
        &specs,
        &targets,
        controller,
        Some(trigger.source),
        TargetedBy::TriggeredAbility,
    )?;
    // Rule 601.2c (by 603.3d): how many targets, and requirements on them
    // together, with the ability's X and the event's amount.
    let mut ctx = ResolutionContext::new(controller, trigger.source);
    ctx.x = trigger.x;
    ctx.event_amount = trigger.event_amount;
    targets::check_target_set(s, &specs, &targets, &ctx)?;
    s.pending_triggers.remove(0);
    s.pending = None;
    push(s, trigger, specs, targets);
    Ok(())
}

/// Rules 601.2h / 608.2h: what paid the cost of casting `source` when it's
/// a spell on the stack ("sacrificed this way"), which its own triggered
/// abilities ("when you cast this spell") see as `Objects::PaidForCost`;
/// nothing for any other source.
fn paid_to_cast(s: &GameState, source: ObjectId) -> Vec<ObjectId> {
    s.stack
        .iter()
        .find(|e| e.source == StackSource::Spell(source))
        .map(|e| e.sacrificed_for_cost.clone())
        .unwrap_or_default()
}
