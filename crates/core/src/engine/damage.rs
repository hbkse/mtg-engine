//! Dealing damage (rule 120) and gaining and losing life (rule 119).
//!
//! Rules implemented here:
//! - 120.3a: damage to a player causes that much life loss; 120.3c: damage
//!   to a planeswalker removes loyalty; 120.3e: damage to a creature is
//!   marked on it; 120.3h / 310.6: damage to a battle removes defense
//!   counters; 120.8: 0 damage isn't dealt.
//! - 702.2b (deathtouch) and 702.15b (lifelink): what the source's
//!   keywords add to its damage.
//! - 615.1 prevention and 614.1a doubling of damage, applied in the order
//!   of rule 616.1 (see `engine::replacement`); 615.7 prevention shields;
//!   702.16b protection.
//! - 119.3: gaining and losing life, with replacement effects (614.1a) and
//!   "whenever you gain / lose life" triggers.

use crate::ability::{Instead, Keyword, PreventionAmount, ProposedEvent, StaticAbility};
use crate::action::GameAction;
use crate::card::CardType;
use crate::effect::Effect;
use crate::engine::ask::{Shown, ask, stopped};
use crate::engine::asker::Asker;
use crate::engine::replacement::{self, Applicable, EffectId};
use crate::engine::resolve::{CountersFrom, put_counters_from};
use crate::engine::targets;
use crate::engine::triggers;
use crate::error::InvalidAction;
use crate::event::GameEvent;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::{ContinuousEffectKind, Decision, GameState};
use crate::target::{FilterZone, ObjectFilter, Target};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum DamageTarget {
    Object(ObjectId),
    Player(PlayerId),
}

impl DamageTarget {
    pub(crate) fn as_target(self) -> crate::target::Target {
        match self {
            DamageTarget::Object(id) => crate::target::Target::Object(id),
            DamageTarget::Player(p) => crate::target::Target::Player(p),
        }
    }
    fn object(self) -> Option<ObjectId> {
        match self {
            DamageTarget::Object(id) => Some(id),
            DamageTarget::Player(_) => None,
        }
    }
}

/// Rules 120.4d / 510.2 / 603.2c: the damage dealt since `since` (this
/// turn's event index) was dealt at the same time: for each player, the
/// life they lost to it, in all (`GameEvent::LifeLost`, 603.2c); for each
/// source, in the
/// order they dealt it, the event of all it dealt
/// (`GameEvent::SourceDealtDamage`); then for each recipient, in the order
/// it was first dealt damage, the event of all it was dealt
/// (`GameEvent::RecipientDealtDamage`).
pub(crate) fn dealt_at_once(s: &mut GameState, since: usize) {
    // Rules 615.5 / 510.2: the additional effects of the preventions that
    // applied once to this damage, right after it, "that many" being all
    // the damage each applied to.
    for p in std::mem::take(&mut s.prevented_at_once) {
        let mut ctx = crate::state::ResolutionContext::new(p.controller, p.effect.0);
        // Rule 615.5: "put a +1/+1 counter on that creature": what the
        // damage would have been dealt to.
        ctx.roles = crate::state::Roles::about(p.to);
        ctx.event_amount = p.amount;
        // Rule 615.12: none of unpreventable damage is prevented.
        ctx.prevented = p.prevented;
        // Rules 615.5 / 608.2d: a choice it asks ("exile a card from your
        // graveyard for each 1 damage prevented this way") is asked of its
        // player as the damage would be dealt, like a replacement's.
        crate::engine::resolve::execute_replacement(s, &p.then, &ctx);
    }
    // Each source: the damage it dealt in all, whether combat damage, and how
    // much of it each recipient was dealt.
    type Dealt = (ObjectId, i32, bool, Vec<(Target, i32)>);
    let mut totals: Vec<Dealt> = vec![];
    // Rules 702.15b / 702.15e: each lifelink source's damage dealt at once
    // is one life gain event for its controller (119.9).
    let mut lifelink: Vec<(ObjectId, PlayerId, i32)> = vec![];
    // Each recipient (player or permanent): the damage, whether combat
    // damage, the sources that dealt it, and how much was excess (120.10).
    type Received = (
        Option<PlayerId>,
        Option<ObjectId>,
        i32,
        bool,
        Vec<ObjectId>,
        i32,
    );
    let mut received: Vec<Received> = vec![];
    // Rules 120.3a / 603.2c: each player's life lost to that damage, in the
    // order they were first dealt it.
    let mut lost: Vec<(PlayerId, i32)> = vec![];
    for e in s.history.this_turn.since(since) {
        if let GameEvent::DamageDealt {
            source,
            player,
            object,
            amount,
            combat,
            lifelink: gainer,
            life_lost,
            excess_amount,
            ..
        } = e
        {
            if let Some(p) = player
                && *life_lost > 0
            {
                match lost.iter_mut().find(|(q, _)| q == p) {
                    Some(l) => l.1 += life_lost,
                    None => lost.push((*p, *life_lost)),
                }
            }
            let recipient = player.map(Target::Player).or(object.map(Target::Object));
            let part = recipient.map(|r| (r, *amount));
            match totals.iter_mut().find(|(src, ..)| src == source) {
                Some(t) => {
                    t.1 += amount;
                    match t.3.iter_mut().find(|(r, _)| Some(*r) == recipient) {
                        Some(r) => r.1 += amount,
                        None => t.3.extend(part),
                    }
                }
                None => totals.push((*source, *amount, *combat, part.into_iter().collect())),
            }
            if let Some(p) = gainer {
                match lifelink
                    .iter_mut()
                    .find(|(src, q, _)| src == source && q == p)
                {
                    Some(t) => t.2 += amount,
                    None => lifelink.push((*source, *p, *amount)),
                }
            }
            match received
                .iter_mut()
                .find(|(p, o, ..)| p == player && o == object)
            {
                Some(r) => {
                    r.2 += amount;
                    r.5 += excess_amount;
                    if !r.4.contains(source) {
                        r.4.push(*source);
                    }
                }
                None => received.push((
                    *player,
                    *object,
                    *amount,
                    *combat,
                    vec![*source],
                    *excess_amount,
                )),
            }
        }
    }
    for (player, amount) in lost {
        triggers::fire(
            s,
            GameEvent::LifeLost {
                player,
                amount,
                paid: false,
                cause: None,
            },
        );
    }
    for (source, player, amount) in lifelink {
        s.log(msg!("log-lifelink", card = s.name_arg(source)));
        // Rules 120.3f / 702.15b: the lifelink source causes the gain.
        gain_life(s, player, amount, Some(source), None);
    }
    for (source, amount, combat, to) in totals {
        triggers::fire(
            s,
            GameEvent::SourceDealtDamage {
                source,
                amount,
                combat,
                to,
            },
        );
    }
    for (player, object, amount, combat, sources, excess_amount) in received {
        triggers::fire(
            s,
            GameEvent::RecipientDealtDamage {
                player,
                object,
                amount,
                combat,
                excess_amount,
                sources,
            },
        );
    }
}

/// Rules 702.2d-e: whether `source` has deathtouch, from any zone, judged
/// by its last known information once it's gone.
pub(crate) fn source_has_deathtouch(s: &GameState, source: ObjectId) -> bool {
    s.characteristics_arc(source)
        .or_else(|| s.last_known.get(&source).map(|o| o.card.clone()))
        .is_some_and(|c| c.has_printed_keyword(Keyword::Deathtouch))
}

/// One damage event: its source (any object can deal damage, 120.2; it is
/// the damage's source, 120.7), recipient, amount and whether it is combat
/// damage (120.2a-b).
pub(crate) type DamageEvent = (ObjectId, DamageTarget, i32, bool);

/// Rule 120.4: damage dealt at the same time (combat damage, 510.2; one
/// instruction, 120.4d) is processed together: first every part of it is
/// modified by prevention and replacement effects (120.4a-b: with their
/// additional effects, 615.5, such as life gained for damage prevented),
/// and only then is the damage dealt processed into its results (120.4c:
/// life loss, marked damage, counters), so that an effect on the results
/// ("damage that would reduce your life total to less than 1") sees the
/// whole event, not part of it. Rule 120.8: 0 damage isn't dealt at all.
/// The caller then has the event occur (120.4d, `dealt_at_once`). First,
/// the players choose what the effects that would modify it leave to them
/// (`choices_made`).
pub(crate) fn deal_simultaneously(s: &mut GameState, events: Vec<DamageEvent>) {
    if !choices_made(s, &events) {
        return;
    }
    // Rule 510.2: every part of it sees each of them face up.
    for (source, target, amount, _) in &events {
        if *amount > 0 {
            turn_up_first(s, *source, *target);
        }
    }
    let mut batch = Batch::default();
    for (source, target, amount, combat) in events {
        modify_event(s, source, target, amount, combat, vec![], &mut batch);
    }
    // Rule 615.7: the shielded players' divisions were for this damage,
    // and so were the choices about static preventions (615.10, 616.1).
    s.shield_divisions.clear();
    s.static_preventions.clear();
    s.static_prevented.clear();
    // Rule 615.5: what else those effects do (120.4: it's part of the
    // event), a "the next time" one once for all the damage it applied to.
    let Applied {
        next_time,
        mut follow_ups,
    } = batch.applied.into_inner();
    for used in next_time {
        follow_ups.extend(shield_follow_up(&used.shield, used.source, used.applied));
    }
    for (effect, ctx) in follow_ups {
        crate::engine::resolve::execute(s, &effect, &ctx);
        if stopped(s) {
            return;
        }
    }
    // Rule 615.13: "whenever damage that would be dealt to you is
    // prevented" triggers once each time a prevention effect is applied to
    // one or more simultaneous damage events and prevents some of it.
    for (_, player, amount) in batch.prevented {
        triggers::fire(s, GameEvent::DamagePrevented { player, amount });
    }
    for (source, target, amount, combat) in batch.dealt {
        damage_results(s, source, target, amount, combat);
    }
}

/// Rule 614.1a: what would deal or be dealt damage is turned face up first,
/// if an effect says so (`face_down::turn_up_first`), where the damage is
/// dealt at all (120.1a).
fn turn_up_first(s: &mut GameState, source: ObjectId, target: DamageTarget) {
    crate::mechanics::face_down::turn_up_first(s, source);
    if let DamageTarget::Object(id) = target {
        crate::mechanics::face_down::turn_up_first(s, id);
    }
}

/// Asks, before `events` are dealt, each choice about preventing or
/// redirecting them (`choice`), and records it; whether all are made.
fn choices_made(s: &mut GameState, events: &[DamageEvent]) -> bool {
    if s.asking.supposing {
        return true;
    }
    while let Some(question) = choice(s, events) {
        let recorded = ask(s, question.clone(), Shown::Now, |s, answer| {
            record(s, &question, answer)
        });
        if recorded.is_none() {
            return false;
        }
    }
    true
}

/// Records `answer` to a choice about damage that would be dealt
/// (`choice`), or says why it isn't one.
fn record(
    s: &mut GameState,
    question: &Decision,
    answer: &GameAction,
) -> Result<(), InvalidAction> {
    match (question, answer) {
        (
            Decision::PreventionShieldChoice {
                player,
                shield,
                recipient,
                sources,
                amount,
            },
            GameAction::ChooseObjects { objects, .. },
        ) => answer_shield_choice(s, *player, *shield, *recipient, sources, *amount, objects),
        (
            Decision::ShieldRecipientChoice {
                player,
                shield,
                recipients,
                amount,
            },
            GameAction::ChooseTargets { targets, .. },
        ) => answer_shield_recipients(s, *player, *shield, recipients, *amount, targets),
        (
            Decision::PreventionDivisionChoice {
                player,
                prevention,
                ability,
                source,
                recipients,
                amount,
            },
            GameAction::ChooseTargets { targets, .. },
        ) => {
            let shares = divided_among(recipients, *amount, targets)?;
            s.log(msg!(
                "log-prevention-division",
                player = s.player_arg(*player),
                card = s.name_arg(*prevention),
                parts = recipient_parts(s, &shares)
            ));
            for (recipient, share) in shares {
                set_share(s, (*prevention, *ability), *source, recipient, share);
            }
            Ok(())
        }
        (Decision::OptionalPreventionChoice { .. }, GameAction::ChooseOption { option, .. }) => {
            answer_optional_prevention(s, question, *option)
        }
        _ => Err(InvalidAction::DecisionPending {
            decision: Box::new(question.clone()),
        }),
    }
}

/// Rule 615.7: the choice of which damage a prevention shield (or a
/// redirection shield, 614.9) applies to, when damage would be dealt at the
/// same time (`events`) to what it protects, more than is left of it, and
/// which of it the shield applies to can change the outcome: first among
/// the recipients it protects (`Decision::ShieldRecipientChoice`), then,
/// for one recipient, among two or more sources
/// (`Decision::PreventionShieldChoice`); the first such choice not made yet
/// (`GameState::shield_divisions`); then those of static preventions
/// (`static_prevention_choice`).
fn choice(s: &GameState, events: &[DamageEvent]) -> Option<Decision> {
    let mut recipients: Vec<DamageTarget> = vec![];
    for &(_, to, _, _) in events {
        if !recipients.contains(&to) {
            recipients.push(to);
        }
    }
    for e in &s.continuous_effects {
        let ContinuousEffectKind::PreventionShield(sh) = &e.kind else {
            continue;
        };
        let prevention = matches!(sh.action, crate::effect::ShieldAction::Prevent);
        let left = match sh.amount {
            Some(n)
                if n > 0
                    && !sh.next_only
                    && (prevention
                        || matches!(sh.action, crate::effect::ShieldAction::RedirectTo(_))) =>
            {
                n
            }
            _ => continue,
        };
        // The damage the shield would apply to: each recipient's, by source.
        let mut parts: Vec<(DamageTarget, Vec<(ObjectId, u32)>)> = vec![];
        for &to in &recipients {
            let mut sources: Vec<(ObjectId, u32)> = vec![];
            for &(source, target, amount, combat) in events {
                // Rule 615.12: unpreventable damage doesn't use up a
                // prevention shield (it can still be redirected, 614.9).
                if target != to
                    || amount <= 0
                    || !shield_applies(s, sh, source, target, combat)
                    || (prevention && damage_cant_be_prevented(s, source, target, combat))
                {
                    continue;
                }
                match sources.iter_mut().find(|(src, _)| *src == source) {
                    Some(entry) => entry.1 += amount as u32,
                    None => sources.push((source, amount as u32)),
                }
            }
            if !sources.is_empty() {
                parts.push((to, sources));
            }
        }
        let division = |to: DamageTarget| {
            s.shield_divisions
                .iter()
                .find(|d| d.shield == e.timestamp && d.recipient == to.as_target())
        };
        // Rule 615.7: first, which recipients' damage it applies to.
        let total: u32 = parts
            .iter()
            .flat_map(|(_, sources)| sources.iter().map(|(_, n)| n))
            .sum();
        let player = sh.controller;
        if parts.len() >= 2 && total > left && parts.iter().all(|(to, _)| division(*to).is_none()) {
            let totals: Vec<(DamageTarget, u32)> = parts
                .iter()
                .map(|(to, sources)| (*to, sources.iter().map(|(_, n)| n).sum()))
                .collect();
            if recipient_division_matters(s, events, e.timestamp, &totals, left) {
                return Some(Decision::ShieldRecipientChoice {
                    player,
                    shield: e.timestamp,
                    recipients: totals.iter().map(|&(to, n)| (to.as_target(), n)).collect(),
                    amount: left,
                });
            }
        }
        // Then, for each recipient, which sources' damage: of its share
        // when the recipients' was divided, else of what's left.
        for (to, sources) in parts {
            let left = match division(to) {
                Some(d) if d.prevented.is_empty() => match d.share {
                    Some(share) => share,
                    None => continue,
                },
                Some(_) => continue,
                None => left,
            };
            let total: u32 = sources.iter().map(|(_, n)| n).sum();
            if sources.len() < 2 || total <= left {
                continue;
            }
            // Rule 615.7: "the player or the controller of the permanent
            // chooses", whoever made the shield.
            let player = match to {
                DamageTarget::Player(p) => p,
                DamageTarget::Object(id) => match s.object(id) {
                    Some(o) => o.controller,
                    None => continue,
                },
            };
            if !division_matters(s, events, e.timestamp, to, &sources, left) {
                continue;
            }
            return Some(Decision::PreventionShieldChoice {
                player,
                shield: e.timestamp,
                recipient: to.as_target(),
                sources,
                amount: left,
            });
        }
    }
    static_prevention_choice(s, events)
}

/// Rules 615.1 / 616.1 / 615.10 / 615.7: the choices the controllers of
/// static prevention abilities make before damage dealt at the same time
/// (`events`) is dealt: for "you may prevent", whether it applies to each
/// source's damage to each player or permanent it protects
/// (`Decision::OptionalPreventionChoice`); for "prevent N of that damage"
/// counting all of a source's damage to what it protects
/// (`PreventionAmount::NPerSource`), how N is divided among them when it
/// is less than that damage and the division can change the outcome
/// (`Decision::PreventionDivisionChoice`). The first not made yet
/// (`GameState::static_preventions`), or `None`.
fn static_prevention_choice(s: &GameState, events: &[DamageEvent]) -> Option<Decision> {
    for (src, index, st) in
        replacement::static_effects_like(s, None, |st| matches!(st, StaticAbility::Prevent { .. }))
    {
        let StaticAbility::Prevent { amount: how, .. } = &st else {
            continue;
        };
        let (optional, inner) = how.unwrapped();
        let per_source = matches!(inner, PreventionAmount::NPerSource(_));
        if !optional && !per_source {
            continue;
        }
        let ability = (src.id, index);
        // Each source's damage to what the ability protects.
        let mut by_source: Vec<(ObjectId, Vec<(DamageTarget, u32)>)> = vec![];
        for &(source, target, amount, combat) in events {
            if amount <= 0
                || !prevent_covers(s, src, &st, source, target, combat)
                || damage_cant_be_prevented(s, source, target, combat)
            {
                continue;
            }
            let i = match by_source.iter().position(|(x, _)| *x == source) {
                Some(i) => i,
                None => {
                    by_source.push((source, vec![]));
                    by_source.len() - 1
                }
            };
            let parts = &mut by_source[i].1;
            match parts.iter_mut().find(|(to, _)| *to == target) {
                Some(p) => p.1 += amount as u32,
                None => parts.push((target, amount as u32)),
            }
        }
        for (source, parts) in by_source {
            if optional {
                for &(to, damage) in &parts {
                    if static_choice(s, ability, source, to).is_some() {
                        continue;
                    }
                    let amount = would_prevent(s, src, inner, to, damage);
                    if amount == 0 {
                        continue;
                    }
                    return Some(Decision::OptionalPreventionChoice {
                        player: src.controller,
                        prevention: src.id,
                        ability: index,
                        source,
                        recipient: to.as_target(),
                        damage,
                        amount,
                    });
                }
            }
            let PreventionAmount::NPerSource(n) = inner else {
                continue;
            };
            let parts: Vec<(DamageTarget, u32)> = parts
                .into_iter()
                .filter(|&(to, _)| {
                    !optional || static_choice(s, ability, source, to).is_some_and(|c| c.applies)
                })
                .collect();
            let n = s.evaluate_amount(n, src.controller, Some(src.id)).max(0) as u32;
            let total: u32 = parts.iter().map(|(_, d)| d).sum();
            let divided = s.static_preventions.iter().any(|c| {
                (c.prevention, c.ability, c.source) == (src.id, index, source) && c.share.is_some()
            });
            if parts.len() < 2 || total <= n || n == 0 || divided {
                continue;
            }
            let outcome = |first: usize| {
                outcome_after(s, events, |copy| {
                    for (to, k) in first_served(&parts, first, n) {
                        set_share(copy, ability, source, to.as_target(), k);
                    }
                })
            };
            let default = outcome(0);
            if (1..parts.len()).any(|i| outcome(i) != default) {
                return Some(Decision::PreventionDivisionChoice {
                    player: src.controller,
                    prevention: src.id,
                    ability: index,
                    source,
                    recipients: parts.iter().map(|&(to, d)| (to.as_target(), d)).collect(),
                    amount: n,
                });
            }
        }
    }
    None
}

/// Rules 615.1 / 616.1 / 615.10: the choice recorded about `source`'s
/// damage to `to` for the static prevention ability `ability`.
fn static_choice(
    s: &GameState,
    ability: (ObjectId, usize),
    source: ObjectId,
    to: DamageTarget,
) -> Option<&crate::state::StaticPreventionChoice> {
    s.static_preventions.iter().find(|c| {
        (c.prevention, c.ability, c.source) == (ability.0, ability.1, source)
            && c.recipient == to.as_target()
    })
}

/// Rule 615.7: records that the static prevention ability `ability`
/// prevents `share` of `source`'s damage to `recipient` (it applies, if it
/// was optional).
fn set_share(
    s: &mut GameState,
    ability: (ObjectId, usize),
    source: ObjectId,
    recipient: crate::target::Target,
    share: u32,
) {
    match s.static_preventions.iter_mut().find(|c| {
        (c.prevention, c.ability, c.source) == (ability.0, ability.1, source)
            && c.recipient == recipient
    }) {
        Some(c) => c.share = Some(share),
        None => s
            .static_preventions
            .push(crate::state::StaticPreventionChoice {
                prevention: ability.0,
                ability: ability.1,
                source,
                recipient,
                applies: true,
                share: Some(share),
            }),
    }
}

/// How much of `damage` dealt to `to` the static prevention ability of
/// `src` with amount `how` would prevent, before any of it is dealt.
fn would_prevent(
    s: &GameState,
    src: &crate::object::GameObject,
    how: &PreventionAmount,
    to: DamageTarget,
    damage: u32,
) -> u32 {
    let n = |a: &crate::effect::Amount| {
        s.evaluate_amount(a, src.controller, Some(src.id)).max(0) as u32
    };
    match how {
        PreventionAmount::All => damage,
        PreventionAmount::N(a) | PreventionAmount::NPerSource(a) => damage.min(n(a)),
        PreventionAmount::AllIfAtMost(a) if damage > n(a) => 0,
        PreventionAmount::AllIfAtMost(_) => damage,
        PreventionAmount::AllBut(k) => damage.saturating_sub(*k),
        PreventionAmount::HalfRoundedUp => damage.div_ceil(2),
        PreventionAmount::OnePerCounter(kind) => match to {
            DamageTarget::Object(id) => s.object(id).map_or(0, |o| o.counter(kind)).min(damage),
            DamageTarget::Player(_) => 0,
        },
        PreventionAmount::Optional(inner) => would_prevent(s, src, inner, to, damage),
    }
}

/// Rules 615.1a / 609.7c: whether the static prevention ability `st` of
/// `src` covers damage from `source` to `target`: combat or not, to what it
/// protects, from the sources it names (wherever they are).
fn prevent_covers(
    s: &GameState,
    src: &crate::object::GameObject,
    st: &StaticAbility,
    source: ObjectId,
    target: DamageTarget,
    combat: bool,
) -> bool {
    let StaticAbility::Prevent {
        combat: kind,
        to,
        to_player,
        from,
        ..
    } = st
    else {
        return false;
    };
    kind.is_none_or(|k| k == combat)
        && prevent_recipient_ok(s, src, to.as_ref(), *to_player, target)
        && prevent_source_ok(s, src, from.as_ref(), source, target)
}

/// Rules 615.1a / 609.7c: whether `source` is what a static prevention
/// ability prevents damage from, wherever it is; anything when it names
/// nothing. `Predicate::Affected` in `from` is the permanent that would be
/// dealt the damage ("dealt to a creature by another creature if they
/// share a color").
fn prevent_source_ok(
    s: &GameState,
    src: &crate::object::GameObject,
    from: Option<&crate::target::ObjectFilter>,
    source: ObjectId,
    target: DamageTarget,
) -> bool {
    from.is_none_or(|f| {
        let mut ctx = crate::state::ResolutionContext::new(src.controller, src.id);
        ctx.affected = target.object();
        source_matches_anywhere(s, f, source, Asker::of(&ctx))
    })
}

/// Rule 615.1a: whether `target` is what a static prevention ability
/// protects: "to [filter permanents]" / "to [players]", anything when it
/// names neither.
fn prevent_recipient_ok(
    s: &GameState,
    src: &crate::object::GameObject,
    to: Option<&crate::target::ObjectFilter>,
    to_player: Option<crate::ability::Who>,
    target: DamageTarget,
) -> bool {
    match (target, to, to_player) {
        (_, None, None) => true,
        (DamageTarget::Object(id), Some(f), _) => {
            targets::object_matches(s, f, id, Asker::new(src.controller, Some(src.id)))
        }
        (DamageTarget::Player(p), _, Some(who)) => {
            GameState::who_ok(who.for_source(s, src.id), p, src.controller)
        }
        _ => false,
    }
}

/// Rules 615.1 / 616.1: records the answer to a
/// `Decision::OptionalPreventionChoice`: option 1 has the ability apply to
/// that damage, 0 not.
fn answer_optional_prevention(
    s: &mut GameState,
    question: &Decision,
    option: usize,
) -> Result<(), InvalidAction> {
    let &Decision::OptionalPreventionChoice {
        player,
        prevention,
        ability,
        source,
        recipient,
        amount,
        ..
    } = question
    else {
        return Err(InvalidAction::NoDecisionPending);
    };
    if option > 1 {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-choose-option-range", max = 1),
        });
    }
    let applies = option == 1;
    let to = match recipient {
        crate::target::Target::Object(id) => DamageTarget::Object(id),
        crate::target::Target::Player(p) => DamageTarget::Player(p),
        crate::target::Target::Unchosen => return Err(InvalidAction::NoDecisionPending),
    };
    s.log(if applies {
        msg!(
            "log-optional-prevention",
            player = s.player_arg(player),
            card = s.name_arg(prevention),
            amount = amount,
            source = s.name_arg(source),
            recipient = target_arg(s, to)
        )
    } else {
        msg!(
            "log-optional-prevention-declined",
            player = s.player_arg(player),
            card = s.name_arg(prevention),
            source = s.name_arg(source),
            recipient = target_arg(s, to)
        )
    });
    s.static_preventions
        .push(crate::state::StaticPreventionChoice {
            prevention,
            ability,
            source,
            recipient,
            applies,
            share: None,
        });
    Ok(())
}

/// Rule 615.7: `targets` as a division of `amount` among `recipients`
/// (each named once for each 1 of its damage, none more often than its
/// damage, `amount` in all): each recipient with its share.
fn divided_among(
    recipients: &[(crate::target::Target, u32)],
    amount: u32,
    targets: &[crate::target::Target],
) -> Result<Vec<(crate::target::Target, u32)>, InvalidAction> {
    let invalid = |reason| Err(InvalidAction::InvalidChoice { reason });
    if targets.len() != amount as usize {
        return invalid(msg!("errors-shield-recipients-total", amount = amount));
    }
    let mut shares: Vec<(crate::target::Target, u32)> =
        recipients.iter().map(|&(to, _)| (to, 0)).collect();
    for t in targets {
        let Some(entry) = shares.iter_mut().find(|(to, _)| to == t) else {
            return invalid(msg!("errors-shield-recipients-recipient"));
        };
        entry.1 += 1;
    }
    if shares
        .iter()
        .zip(recipients)
        .any(|((_, chosen), (_, dealt))| chosen > dealt)
    {
        return invalid(msg!("errors-shield-recipients-too-much"));
    }
    Ok(shares)
}

/// "N of the damage to [recipient]" for each recipient given some of a
/// division, as one list for the log.
fn recipient_parts(s: &GameState, shares: &[(crate::target::Target, u32)]) -> Arg {
    crate::engine::log::and_list(
        shares
            .iter()
            .filter(|(_, n)| *n > 0)
            .filter_map(|&(to, n)| {
                let to = match to {
                    crate::target::Target::Object(id) => DamageTarget::Object(id),
                    crate::target::Target::Player(p) => DamageTarget::Player(p),
                    crate::target::Target::Unchosen => return None,
                };
                Some(
                    msg!(
                        "log-shield-division-recipient-part",
                        amount = n,
                        recipient = target_arg(s, to)
                    )
                    .into(),
                )
            })
            .collect(),
    )
}

/// The state after `events` are dealt on a copy of `s` with `divisions`
/// recorded (each replacing any recorded for its shield and recipient), all
/// but the record of which source dealt damage (the history, each
/// permanent's "has dealt damage" marks, rule 120.1) and the log: damage
/// the same in what it does is interchangeable.
fn outcome_with(
    s: &GameState,
    events: &[DamageEvent],
    divisions: Vec<crate::state::ShieldDivision>,
) -> GameState {
    outcome_after(s, events, |copy| {
        for d in divisions {
            copy.shield_divisions
                .retain(|x| (x.shield, x.recipient) != (d.shield, d.recipient));
            copy.shield_divisions.push(d);
        }
    })
}

/// The state after `events` are dealt on a copy of `s` once `record` has
/// recorded choices on it, compared as `outcome_with` says.
fn outcome_after(
    s: &GameState,
    events: &[DamageEvent],
    record: impl FnOnce(&mut GameState),
) -> GameState {
    let mut copy = crate::engine::ask::trial(s);
    record(&mut copy);
    let since = copy.history.this_turn.len();
    deal_simultaneously(&mut copy, events.to_vec());
    dealt_at_once(&mut copy, since);
    copy.history = s.history.clone();
    for (id, o) in s.objects.iter() {
        if let Some(c) = copy.object_mut(*id)
            && (c.dealt_damage, c.dealt_combat_damage) != (o.dealt_damage, o.dealt_combat_damage)
        {
            c.dealt_damage = o.dealt_damage;
            c.dealt_combat_damage = o.dealt_combat_damage;
        }
    }
    copy.asking = s.asking.clone();
    copy.log = s.log.clone();
    copy.replacement_choices = s.replacement_choices.clone();
    copy
}

/// `left` given out to `parts` (each with how much it can take) in order,
/// the one at `first` first.
fn first_served<T: Copy>(parts: &[(T, u32)], first: usize, left: u32) -> Vec<(T, u32)> {
    let mut order = parts.to_vec();
    let lead = order.remove(first);
    order.insert(0, lead);
    let mut rest = left;
    order
        .into_iter()
        .map(|(x, n)| {
            let k = n.min(rest);
            rest -= k;
            (x, k)
        })
        .collect()
}

/// Rule 615.7: whether which of `sources`' damage (each with how much) the
/// shield with timestamp `shield` applies to of what `events` deal to `to`
/// changes the outcome: the damage is dealt on copies of the state, the
/// shield's `left` going first to each source in turn, and their results
/// compared (`outcome_with`).
fn division_matters(
    s: &GameState,
    events: &[DamageEvent],
    shield: u64,
    to: DamageTarget,
    sources: &[(ObjectId, u32)],
    left: u32,
) -> bool {
    let outcome = |first: usize| {
        outcome_with(
            s,
            events,
            vec![crate::state::ShieldDivision {
                shield,
                recipient: to.as_target(),
                prevented: first_served(sources, first, left),
                share: None,
            }],
        )
    };
    let default = outcome(0);
    (1..sources.len()).any(|i| outcome(i) != default)
}

/// Rule 615.7: whether which recipients' damage (`recipients`, each with
/// how much the shield could apply to) the shield with timestamp `shield`
/// applies to changes the outcome: the shield's `left` going first to each
/// recipient in turn, compared as `division_matters` does.
fn recipient_division_matters(
    s: &GameState,
    events: &[DamageEvent],
    shield: u64,
    recipients: &[(DamageTarget, u32)],
    left: u32,
) -> bool {
    let outcome = |first: usize| {
        let shares = first_served(recipients, first, left)
            .into_iter()
            .map(|(to, k)| crate::state::ShieldDivision {
                shield,
                recipient: to.as_target(),
                prevented: vec![],
                share: Some(k),
            })
            .collect();
        outcome_with(s, events, shares)
    };
    let default = outcome(0);
    (1..recipients.len()).any(|i| outcome(i) != default)
}

/// Rule 615.7: of `applicable` damage from `source` to `target`, how much
/// the shield with timestamp `shield` may apply to as the shielded player
/// divided it (`GameState::shield_divisions`): among the sources, or the
/// recipient's share in the order the damage is dealt; counting that much
/// of the division used; all of it when it wasn't divided.
fn divided(
    s: &mut GameState,
    shield: u64,
    source: ObjectId,
    target: DamageTarget,
    applicable: i32,
) -> i32 {
    let Some(d) = s
        .shield_divisions
        .iter_mut()
        .find(|d| d.shield == shield && d.recipient == target.as_target())
    else {
        return applicable;
    };
    let left = if d.prevented.is_empty() {
        match &mut d.share {
            Some(share) => share,
            None => return 0,
        }
    } else {
        match d.prevented.iter_mut().find(|(src, _)| *src == source) {
            Some(entry) => &mut entry.1,
            None => return 0,
        }
    };
    let n = applicable.clamp(0, *left as i32);
    *left -= n as u32;
    n
}

/// Rule 615.7: records the answer to a `Decision::PreventionShieldChoice`: `objects` names
/// each source once for each 1 of its damage the shield applies to,
/// `amount` in all, none more often than its damage.
fn answer_shield_choice(
    s: &mut GameState,
    player: PlayerId,
    shield: u64,
    recipient: crate::target::Target,
    sources: &[(ObjectId, u32)],
    amount: u32,
    objects: &[ObjectId],
) -> Result<(), InvalidAction> {
    let invalid = |reason| Err(InvalidAction::InvalidChoice { reason });
    if objects.len() != amount as usize {
        return invalid(msg!("errors-shield-division-total", amount = amount));
    }
    let mut prevented: Vec<(ObjectId, u32)> = sources.iter().map(|&(src, _)| (src, 0)).collect();
    for id in objects {
        let Some(entry) = prevented.iter_mut().find(|(src, _)| src == id) else {
            return invalid(msg!("errors-shield-division-source"));
        };
        entry.1 += 1;
    }
    if prevented
        .iter()
        .zip(sources)
        .any(|((_, chosen), (_, dealt))| chosen > dealt)
    {
        return invalid(msg!("errors-shield-division-too-much"));
    }
    s.log(msg!(
        "log-shield-division",
        player = s.player_arg(player),
        parts = crate::engine::log::and_list(
            prevented
                .iter()
                .filter(|(_, n)| *n > 0)
                .map(|&(src, n)| msg!(
                    "log-shield-division-part",
                    amount = n,
                    source = s.name_arg(src)
                )
                .into())
                .collect()
        )
    ));
    // It replaces the recipient's share, if one was chosen.
    s.shield_divisions
        .retain(|d| (d.shield, d.recipient) != (shield, recipient));
    s.shield_divisions.push(crate::state::ShieldDivision {
        shield,
        recipient,
        prevented,
        share: None,
    });
    Ok(())
}

/// Rule 615.7: records the answer to a `Decision::ShieldRecipientChoice`:
/// `targets` names each recipient once for each 1 of its damage the shield
/// applies to, `amount` in all, none more often than its damage.
fn answer_shield_recipients(
    s: &mut GameState,
    player: PlayerId,
    shield: u64,
    recipients: &[(crate::target::Target, u32)],
    amount: u32,
    targets: &[crate::target::Target],
) -> Result<(), InvalidAction> {
    let shares = divided_among(recipients, amount, targets)?;
    s.log(msg!(
        "log-shield-division",
        player = s.player_arg(player),
        parts = recipient_parts(s, &shares)
    ));
    for (recipient, share) in shares {
        s.shield_divisions.push(crate::state::ShieldDivision {
            shield,
            recipient,
            prevented: vec![],
            share: Some(share),
        });
    }
    Ok(())
}

/// Damage dealt at the same time, as it is being modified.
#[derive(Default)]
struct Batch {
    /// The modified damage events still to be dealt.
    dealt: Vec<DamageEvent>,
    /// The damage each prevention effect prevented that would have been
    /// dealt to each player (rule 615.13).
    prevented: Vec<(EffectId, PlayerId, i32)>,
    applied: std::cell::RefCell<Applied>,
}

/// What the effects that modified damage dealt at the same time leave.
#[derive(Default)]
struct Applied {
    /// The "the next time" shields used up by this damage.
    next_time: Vec<NextTime>,
    /// Rule 615.5: the additional effects, followed once all of the damage
    /// is modified.
    follow_ups: Vec<(Effect, crate::state::ResolutionContext)>,
}

/// Rules 615.8 / 510.2: a "the next time [damage would be dealt]" shield
/// that applied to part of the damage dealt at the same time: that damage
/// is the next instance, so it applies to all of it (each source's, each
/// recipient's), and to none dealt afterwards.
struct NextTime {
    timestamp: u64,
    shield: crate::state::PreventionShield,
    /// The first source whose damage it applied to.
    source: ObjectId,
    /// How much damage it applied to, in all.
    applied: i32,
}

/// The amount of a damage event as it's being modified.
#[derive(Clone)]
struct Modified {
    amount: i32,
    /// The effects that have modified it (614.5), so that they don't apply
    /// again to damage redirected from it.
    by: Vec<EffectId>,
}

/// Rule 616.1e: another order of the same effects is another outcome only
/// if the amount differs.
impl PartialEq for Modified {
    fn eq(&self, other: &Modified) -> bool {
        self.amount == other.amount
    }
}

/// Rule 614.9: the static redirection effect that applies to damage from
/// `source` to `target` ("all damage that would be dealt to you [and other
/// permanents you control] is dealt to [a permanent / the source's
/// controller] instead"), earliest timestamp first, other than those in
/// `applied` (614.5: an effect doesn't apply again to the event it
/// modified), with what it redirects to (a creature, planeswalker, battle
/// or player, other than `target`), the effect's identity, and who may
/// decline it ("you may have that damage dealt to you instead").
fn static_redirect(
    s: &GameState,
    source: ObjectId,
    target: DamageTarget,
    combat: bool,
    applied: &[EffectId],
) -> Option<(DamageTarget, EffectId, Option<PlayerId>)> {
    if damage_is_fixed(s, source, target) {
        return None;
    }
    replacement::static_effects_like(s, None, |st| matches!(st, StaticAbility::Replace { .. }))
        .into_iter()
        .filter(|(src, index, _)| !applied.contains(&EffectId::Static(src.id, *index)))
        .filter_map(|(src, index, st)| {
            let StaticAbility::Replace { event, instead } = st else {
                return None;
            };
            let (instead, may_decline) = match instead {
                Instead::Optional(inner) => (*inner, Some(src.controller)),
                instead => (instead, None),
            };
            if !matches!(
                instead,
                Instead::RedirectTo(_)
                    | Instead::RedirectToSourcesController
                    | Instead::RedirectToYou
                    | Instead::RedirectToItsController
            ) {
                return None;
            }
            let by = Asker::new(src.controller, Some(src.id));
            if !damage_event_is(s, &event, source, target, combat, by, true) {
                return None;
            }
            let candidates: Vec<DamageTarget> = match instead {
                Instead::RedirectTo(filter) => {
                    targets::matching_objects(s, &filter, Asker::new(src.controller, Some(src.id)))
                        .into_iter()
                        .map(DamageTarget::Object)
                        .collect()
                }
                Instead::RedirectToYou => vec![DamageTarget::Player(src.controller)],
                Instead::RedirectToItsController => match target {
                    DamageTarget::Object(id) => s
                        .object(id)
                        .map(|o| DamageTarget::Player(o.controller))
                        .into_iter()
                        .collect(),
                    DamageTarget::Player(_) => vec![],
                },
                // Rules 109.4 / 113.7a: the spell's controller, or the
                // object's as it last existed.
                _ => s
                    .last_known_object(source)
                    .map(|o| DamageTarget::Player(o.controller))
                    .into_iter()
                    .collect(),
            };
            candidates
                .into_iter()
                .find(|to| *to != target && can_be_dealt_damage(s, to.as_target()))
                .map(|to| {
                    let effect = EffectId::Static(src.id, index);
                    (src.timestamp, to, effect, may_decline)
                })
        })
        .min_by_key(|(timestamp, _, effect, _)| (*timestamp, *effect))
        .map(|(_, to, effect, may_decline)| (to, effect, may_decline))
}

/// Rules 614.1a / 614.9: whether `player`, who may have this damage dealt
/// to `to` instead of `target`, chooses to, asked before it's dealt.
fn redirection_chosen(
    s: &mut GameState,
    player: PlayerId,
    source: ObjectId,
    target: DamageTarget,
    amount: i32,
    to: DamageTarget,
) -> bool {
    let question = Decision::OptionalRedirection {
        player,
        source,
        target: target.as_target(),
        amount,
        to: to.as_target(),
    };
    ask(s, question, Shown::BeforeTheAction, |_, answer| {
        crate::engine::ask::yes_or_no(answer)
    })
    .unwrap_or(false)
}

/// Rules 120.4a-b: modifies one damage event by the prevention and
/// replacement effects that apply to it (those in `applied` already
/// applied to it, rule 614.5), adding what is left of it
/// (and any damage redirected elsewhere, 614.9) to `batch`.
fn modify_event(
    s: &mut GameState,
    source: ObjectId,
    target: DamageTarget,
    amount: i32,
    combat: bool,
    mut applied: Vec<EffectId>,
    batch: &mut Batch,
) {
    // Rule 107.1b: a negative amount (damage equal to a negative power)
    // deals 0. Rule 614.7a: a source that would deal 0 damage deals none, so there
    // is no event for replacement effects to modify.
    if amount <= 0 {
        return;
    }
    let affected = match target {
        DamageTarget::Player(p) => p,
        DamageTarget::Object(id) => match s.object(id) {
            Some(o) => o.controller,
            None => return,
        },
    };
    // Rule 120.1a: damage can't be dealt to an object that isn't a
    // creature, planeswalker or battle (a land that stopped being a
    // creature, say): there is no damage event at all.
    if let DamageTarget::Object(id) = target {
        let damageable = s.object(id).is_some_and(|o| o.is_on_battlefield())
            && s.characteristics_arc(id).is_some_and(|c| {
                c.is_creature()
                    || c.has_type(CardType::Planeswalker)
                    || c.has_type(CardType::Battle)
            });
        if !damageable {
            return;
        }
    }
    turn_up_first(s, source, target);
    // Rule 614.9: "all damage that would be dealt to you [and other
    // permanents you control] is dealt to [a permanent] instead": a
    // redirection, which does nothing if that permanent is no longer a
    // creature, planeswalker or battle on the battlefield. The redirected
    // damage is a modified event, to which other effects apply (616.1).
    while let Some((to, effect, may_decline)) = static_redirect(s, source, target, combat, &applied)
    {
        applied.push(effect);
        if let Some(player) = may_decline
            && !redirection_chosen(s, player, source, target, amount, to)
        {
            // Rule 614.5: it had its opportunity; another may apply.
            continue;
        }
        s.log(msg!(
            "log-damage-redirected",
            target = target_arg(s, target),
            to = target_arg(s, to)
        ));
        modify_event(s, source, to, amount, combat, applied, batch);
        return;
    }
    let mut modified = Modified {
        amount,
        by: applied.clone(),
    };
    // Damage a resolved redirection shield sends elsewhere (614.9): a
    // modified event of its own, to which effects that haven't modified it
    // yet apply (614.5).
    let mut redirected: Vec<(DamageTarget, Modified)> = vec![];
    let Batch {
        prevented: batch_prevented,
        applied: batch_applied,
        ..
    } = &mut *batch;
    let batch_applied = &*batch_applied;
    replacement::apply_all(
        s,
        &mut modified,
        affected,
        target.as_target(),
        |s, event| {
            let to = match target {
                DamageTarget::Player(p) => s.player_arg(p),
                DamageTarget::Object(id) => s.name_arg(id),
            };
            msg!(
                "replacement-event-damage",
                amount = event.amount,
                source = s.name_arg(source),
                target = to
            )
        },
        |s, event| {
            damage_modifiers(
                s,
                source,
                target,
                combat,
                event.amount,
                &batch_applied.borrow().next_time,
            )
            .into_iter()
            .filter(|a| !applied.contains(&a.id))
            .map(|a| Applicable {
                kind: (a.id, a.kind),
                id: a.id,
                timestamp: a.timestamp,
                label: a.label,
                side_effects: a.side_effects,
            })
            .collect()
        },
        |s, event, (effect, kind)| {
            event.by.push(effect);
            let (redirect, prevented) = modify_damage(
                s,
                source,
                target,
                combat,
                &mut event.amount,
                kind,
                batch_applied,
            );
            redirected.extend(redirect.map(|(to, amount)| {
                let by = event.by.clone();
                (to, Modified { amount, by })
            }));
            if let DamageTarget::Player(p) = target
                && prevented > 0
            {
                match batch_prevented
                    .iter_mut()
                    .find(|(e, q, _)| *e == effect && *q == p)
                {
                    Some(entry) => entry.2 += prevented,
                    None => batch_prevented.push((effect, p, prevented)),
                }
            }
        },
    );
    // Rule 615.6: damage that is prevented never happens: nothing of it
    // (life loss, marked damage, lifelink, "deals damage" triggers) occurs.
    if modified.amount > 0 {
        batch.dealt.push((source, target, modified.amount, combat));
    }
    for (to, part) in redirected {
        modify_event(s, source, to, part.amount, combat, part.by, batch);
    }
}

/// Rules 120.3 / 120.4c: processes `amount` damage that `source` deals to
/// `target`, as modified, into its results.
fn damage_results(
    s: &mut GameState,
    source: ObjectId,
    target: DamageTarget,
    amount: i32,
    combat: bool,
) {
    // Rule 614.6: the modified event is what happens; everything below,
    // triggers included, sees the modified amount.
    let source_name = s.name_arg(source);
    // Rules 702.2d / 702.15d: deathtouch and lifelink work from any zone;
    // 702.2e / 702.15c: a source no longer where it was expected to be is
    // judged by its last known information.
    let source_chars = s
        .characteristics_arc(source)
        .or_else(|| s.last_known.get(&source).map(|o| o.card.clone()));
    let source_controller = s
        .object(source)
        .or_else(|| s.last_known.get(&source).map(|o| &**o))
        .map(|o| o.controller);
    // Rules 120.3 / 702.80a: "as though its source had [keyword]".
    let as_though = as_though_source_had(
        s,
        source,
        match target {
            DamageTarget::Player(p) => Some(p),
            _ => None,
        },
    );
    let has = |k| {
        source_chars
            .as_ref()
            .is_some_and(|c| c.has_printed_keyword(k))
            || as_though.contains(&k)
    };
    // Rules 700.1 / 603.10: the source as it deals the damage, for looking
    // back at it later.
    let source_as_dealt = source_chars
        .as_ref()
        .zip(source_controller)
        .map(|(card, c)| {
            std::sync::Arc::new(crate::event::LastKnown::new(card.clone(), c, card.is_token))
        });
    let lifelink = has(Keyword::Lifelink);
    let deathtouch = has(Keyword::Deathtouch);
    // Rules 702.80b-c / 702.90d-e: likewise wither and infect.
    let infect = has(Keyword::Infect);
    let wither = has(Keyword::Wither) || infect;
    match target {
        DamageTarget::Player(p) => {
            let mut life_lost = 0;
            // Rules 120.3a / 119.2: damage to a player causes that much life loss.
            s.log(msg!(
                "log-deals-damage",
                source = source_name.clone(),
                amount = amount,
                target = s.player_arg(p)
            ));
            if infect {
                // Rules 120.3b / 702.90b: poison counters, not life loss.
                // Rule 122.6: put by the source's controller.
                let by = source_controller.unwrap_or(p);
                s.give_player_counters(p, &crate::object::CounterKind::poison(), amount as u32, by);
            } else {
                // Rules 614.1a / 120.3a: "damage that would reduce your
                // life total to less than N reduces it to N instead".
                // "Damage doesn't cause you to lose life" (101.2): it's dealt
                // all the same.
                let loss = match life_floor(s, source, p, combat) {
                    _ if s.damage_costs_no_life(p) => 0,
                    Some(floor) => amount.min((s.player(p).life - floor).max(0)),
                    None => amount,
                };
                // Rules 120.3a / 603.2c: the loss happens now; its event comes once
                // for all the damage dealt at the same time
                // (`dealt_at_once`).
                life_lost = lose_life_without_event(s, p, loss, false);
            }
            // Rules 120.3g / 702.164c: combat damage from a creature with
            // toxic also makes its controller give the player poison
            // counters equal to its total toxic value (702.164b), judged
            // as it last existed if it has left (702.164c, like 702.15d).
            let toxic = source_chars
                .as_ref()
                .filter(|c| c.is_creature())
                .map_or(0, |c| c.total_toxic_value());
            if combat && toxic > 0 {
                let by = source_controller.unwrap_or(p);
                s.give_player_counters(p, &crate::object::CounterKind::poison(), toxic, by);
            }
            // Rules 120.2a / 120.2b: combat damage, or damage dealt by a
            // spell or ability.
            triggers::fire(
                s,
                GameEvent::DamageDealt {
                    source,
                    player: Some(p),
                    object: None,
                    amount,
                    combat,
                    excess: false,
                    excess_amount: 0,
                    lifelink: lifelink.then_some(source_controller).flatten(),
                    source_controller,
                    object_controller: None,
                    source_as_dealt: source_as_dealt.clone(),
                    life_lost,
                },
            );
        }
        DamageTarget::Object(id) => {
            let Some(chars) = s.characteristics_arc(id) else {
                return;
            };
            // Rule 120.1a: it may have stopped being a creature,
            // planeswalker or battle while the damage was modified.
            if !(chars.is_creature()
                || chars.has_type(CardType::Planeswalker)
                || chars.has_type(CardType::Battle))
            {
                return;
            }
            // Rules 120.6 / 120.10: lethal damage, with what's marked.
            let lethal = lethal_damage_left(s, id, s.object(id).map_or(0, |o| o.damage));
            let loyalty_floor = loyalty_floor(s, source, id, combat);
            let Some(obj) = s.object_mut(id) else { return };
            if !obj.is_on_battlefield() {
                return;
            }
            // Rule 120.10: excess damage is damage beyond lethal damage to
            // a creature (with the damage already marked) or beyond a
            // planeswalker's loyalty; the damage of several sources dealt
            // at once adds up as each is marked. Rules 120.4a / 702.2c:
            // from a source with deathtouch, any nonzero amount is lethal.
            let lethal = if deathtouch { lethal.min(1) } else { lethal };
            // The smallest of the thresholds (lethal damage, loyalty,
            // defense) for an object that is several of them.
            let mut threshold: Option<i32> = chars.is_creature().then_some(lethal);
            let mut excess = chars.is_creature() && amount > lethal;
            let mut loyalty_removed = 0;
            if chars.has_type(CardType::Planeswalker) {
                let loyalty = obj.counter(&CounterKind::Loyalty) as i32;
                threshold = Some(threshold.map_or(loyalty, |t| t.min(loyalty)));
                if amount > loyalty {
                    excess = true;
                }
                // Rules 120.3c / 306.8: damage to a planeswalker removes
                // that many loyalty counters; 614.1a: "instead all but N of
                // those counters are removed" when it would remove them all.
                // The counters are removed below, as the event that
                // "whenever loyalty counters are removed" sees.
                let loyalty = obj.counter(&CounterKind::Loyalty);
                let left = loyalty.saturating_sub(amount as u32);
                let left = match loyalty_floor {
                    Some(n) if left == 0 => loyalty.min(n),
                    _ => left,
                };
                loyalty_removed = loyalty - left;
            }
            if chars.is_creature() && !wither {
                // Rule 120.3e: damage to a creature is marked on it.
                obj.damage += amount;
                *obj.damage_by_source.entry(source).or_default() += amount;
            }
            // Rule 702.2b: damage from a deathtouch source, even as -1/-1
            // counters, makes it destroyed (704.5h).
            if chars.is_creature() && deathtouch {
                obj.deathtouch_damage = true;
            }
            // Rules 120.4a / 120.10: excess damage to a battle is damage
            // beyond its defense (310.4c: its defense counters).
            let battle = chars.has_type(CardType::Battle);
            if battle {
                let defense = obj.counter(&CounterKind::defense()) as i32;
                threshold = Some(threshold.map_or(defense, |t| t.min(defense)));
                if amount > defense {
                    excess = true;
                }
            }
            let excess_amount = threshold.map_or(0, |t| (amount - t).max(0));
            let name = obj.name_arg();
            // Rule 110.2: its controller as the damage is dealt.
            let object_controller = Some(obj.controller);
            s.log(msg!(
                "log-deals-damage",
                source = source_name.clone(),
                amount = amount,
                target = name
            ));
            if loyalty_removed > 0 {
                // Rules 120.3c / 306.8: removed by a game rule (no player).
                crate::engine::resolve::remove_counters(
                    s,
                    id,
                    &CounterKind::Loyalty,
                    loyalty_removed,
                    None,
                );
            }
            if battle {
                // Rules 120.3h / 310.6: damage to a battle removes that many
                // defense counters (the last one removed triggers a Siege's
                // ability, 310.12b).
                crate::engine::resolve::remove_counters(
                    s,
                    id,
                    &CounterKind::defense(),
                    amount as u32,
                    None,
                );
            }
            triggers::fire(
                s,
                GameEvent::DamageDealt {
                    source,
                    player: None,
                    object: Some(id),
                    amount,
                    combat,
                    excess,
                    excess_amount,
                    lifelink: lifelink.then_some(source_controller).flatten(),
                    source_controller,
                    object_controller,
                    source_as_dealt: source_as_dealt.clone(),
                    life_lost: 0,
                },
            );
            if chars.is_creature() && wither {
                // Rules 120.3d / 702.80a / 702.90c: -1/-1 counters instead,
                // put by the source's controller.
                let controller = s.object(id).map_or(PlayerId(0), |o| o.controller);
                // Rules 614.16 / 510.2: combat damage is no effect's.
                let from = match combat {
                    true => CountersFrom::CostOrGame,
                    false => CountersFrom::Effect,
                };
                put_counters_from(
                    s,
                    id,
                    &CounterKind::MinusOneMinusOne,
                    amount as u32,
                    source_controller.unwrap_or(controller),
                    from,
                );
            }
        }
    }
    if let Some(src) = s.object_mut(source).filter(|o| o.is_on_battlefield()) {
        // Rule 120.1: it has dealt damage (combat damage, if it was).
        src.dealt_damage = true;
        src.dealt_combat_damage |= combat;
    }
    // Rules 702.15b / 120.3f: lifelink's life gain comes once for all the
    // damage this source deals at the same time (`dealt_at_once`).
}

/// Rules 614.1a / 120.3c: how many loyalty counters damage from `source`
/// to the permanent `id` that would remove all of them leaves instead
/// ("instead all but one of those counters are removed"), if an effect
/// says so; the most such effect leaves.
fn loyalty_floor(s: &GameState, source: ObjectId, id: ObjectId, combat: bool) -> Option<u32> {
    replacement::static_effects_like(s, None, |st| {
        matches!(
            st,
            StaticAbility::Replace {
                instead: Instead::RemovesAllButCounters(_),
                ..
            }
        )
    })
    .into_iter()
    .filter_map(|(src, _, st)| match st {
        StaticAbility::Replace {
            event,
            instead: Instead::RemovesAllButCounters(n),
        } if damage_event_is(
            s,
            &event,
            source,
            DamageTarget::Object(id),
            combat,
            Asker::new(src.controller, Some(src.id)),
            true,
        ) =>
        {
            Some(n)
        }
        _ => None,
    })
    .max()
}

/// Rule 614.1a: the highest life total that damage from `source` to `p`
/// can't reduce `p`'s below ("reduces it to N instead"), if any.
fn life_floor(s: &GameState, source: ObjectId, p: PlayerId, combat: bool) -> Option<i32> {
    replacement::static_effects_like(s, None, |st| {
        matches!(
            st,
            StaticAbility::Replace {
                instead: Instead::ReducesLifeTotalTo(_),
                ..
            }
        )
    })
    .into_iter()
    .filter_map(|(src, _, st)| match st {
        StaticAbility::Replace {
            event,
            instead: Instead::ReducesLifeTotalTo(n),
        } if damage_event_is(
            s,
            &event,
            source,
            DamageTarget::Player(p),
            combat,
            Asker::new(src.controller, Some(src.id)),
            true,
        ) =>
        {
            Some(n)
        }
        _ => None,
    })
    .max()
}

/// How much of a damage event a prevention effect prevents.
#[derive(Clone)]
enum Prevented {
    /// Rule 615.1a: all of it.
    All,
    /// Rule 615.10: N of it.
    Some(u32),
    /// All but N of it.
    AllBut(u32),
    /// Rule 107.1a: half of it, rounded up.
    HalfRoundedUp,
    /// One for each [kind] counter on this permanent, removing one for each
    /// 1 prevented.
    OnePerCounter(ObjectId, CounterKind),
    /// Rule 615.10: of N of a source's damage to everything a static
    /// ability protects together (`PreventionAmount::NPerSource`), the
    /// `left` it may still prevent of this damage; the ability (its
    /// permanent and number) records what it prevents
    /// (`GameState::static_prevented`).
    OfSource {
        left: u32,
        ability: (ObjectId, usize),
    },
}

impl Prevented {
    /// How much of `amount` this would prevent.
    fn of(&self, s: &GameState, amount: i32) -> i32 {
        let amount = amount.max(0);
        match self {
            Prevented::All => amount,
            Prevented::Some(n) => amount.min(*n as i32),
            Prevented::AllBut(n) => (amount - *n as i32).max(0),
            Prevented::HalfRoundedUp => (amount + 1) / 2,
            Prevented::OnePerCounter(id, kind) => {
                amount.min(s.object(*id).map_or(0, |o| o.counter(kind)) as i32)
            }
            Prevented::OfSource { left, .. } => amount.min(*left as i32),
        }
    }
}

/// How a replacement or prevention effect modifies a damage event.
enum DamageModifier {
    /// Rules 615.1a / 615.10: a prevention effect ("prevent all [combat]
    /// damage ..." including 702.16b protection, "prevent N of that
    /// damage", "all but N"); 615.5: then this effect, for this controller
    /// with this source as "this", `Amount::EventAmount` being the damage
    /// prevented; once for all the damage dealt at the same time to what
    /// it protects when it's the static ability with this index (510.2:
    /// "if damage would be dealt to [it]", not "if a source would deal
    /// damage").
    Prevent(Prevented, Option<PreventThen>),
    /// Rule 614.1a: "it deals double that damage instead".
    Double,
    /// Rule 614.1a: "it deals triple that damage instead".
    Triple,
    /// Rules 614.1a / 107.1a: "it deals half that damage, rounded down (or
    /// up), instead".
    Half(bool),
    /// Rule 614.1a: "it deals that much damage plus N instead".
    Plus(i32),
    /// Rule 614.1a: "deals N damage instead" (from less, or more, than N).
    SetTo(i32),
    /// Rules 615.7-615.9 / 614.9: a prevention or redirection shield from a
    /// resolved spell or ability (the continuous effect with this
    /// timestamp).
    ResolvedShield(u64),
    /// Rule 122.1c: the shield counters on this permanent: prevent the
    /// damage and remove a shield counter from it.
    ShieldCounter(ObjectId),
    /// Rule 614.1a: "instead [effect], then the damage is dealt": the
    /// effect, followed for this controller with this source as "this".
    EffectFirst(Box<crate::effect::Effect>, PlayerId, ObjectId),
    /// Rule 614.1a: "[effect] instead": no damage is dealt; the effect happens
    /// for this controller with this source as "this", what would have been
    /// dealt the damage as `Objects::Triggering` ("that creature") and "that
    /// many" the amount (`Amount::EventAmount`).
    EffectInstead(Box<crate::effect::Effect>, PlayerId, ObjectId),
}

/// Rule 615.5: the additional effect of a static prevention ability, for
/// this controller with this source as "this"; `at_once`: the static
/// ability's index when it applies once to the damage dealt at the same
/// time (`GameState::prevented_at_once`).
struct PreventThen {
    effect: Box<crate::effect::Effect>,
    controller: PlayerId,
    source: ObjectId,
    at_once: Option<usize>,
}

impl DamageModifier {
    const PREVENT_ALL: DamageModifier = DamageModifier::Prevent(Prevented::All, None);
}

/// Whether a resolved shield applies to `amount` damage from `source` to
/// `target` (rules 615.7-615.9, 614.9).
/// Rule 609.7a: a source chosen as the object it became after leaving the
/// zone it was in (the card a creature sacrificed to activate an ability
/// on the stack became) still names that object: damage from it as it last
/// existed is from the chosen source.
fn chosen_as_it_became(s: &GameState, chosen: ObjectId, source: ObjectId) -> bool {
    s.object(source).is_none() && s.object(chosen).is_some_and(|o| o.came_from(source))
}

fn shield_applies(
    s: &GameState,
    shield: &crate::state::PreventionShield,
    source: ObjectId,
    target: DamageTarget,
    combat: bool,
) -> bool {
    // Rules 615.8 / 120.3: a shield on a source's damage protects whatever
    // it would be dealt to.
    let protects = shield.any_recipient
        || match target {
            DamageTarget::Player(p) => shield.players.contains(&p),
            DamageTarget::Object(id) => {
                shield.objects.contains(&id)
                    // Rule 611.2c: permanents matching as it would be dealt.
                    || shield.matching.iter().any(|f| {
                        targets::object_matches(s, f, id, Asker::new(shield.controller, shield.origin))
                    })
            }
        };
    protects
        && shield.combat.is_none_or(|k| k == combat)
        && shield.source.is_none_or(|src| src == source || chosen_as_it_became(s, src, source))
        // Rule 615.9: the source's properties are rechecked now; 609.7b: a
        // source that left the battlefield (an ability's, 113.7a) as it
        // last existed.
        && shield.recheck.as_ref().is_none_or(|f| {
            source_matches_anywhere(s, f, source, Asker::new(shield.controller, shield.origin))
        })
        // Rule 614.9: damage isn't redirected to where it would be dealt;
        // 101.2: nor when it can't be dealt elsewhere.
        && shield.redirect_to != Some(target.as_target())
        && !(matches!(shield.action, crate::effect::ShieldAction::RedirectTo(_))
            && damage_is_fixed(s, source, target))
}

/// Rules 113.7a / 608.2h / 609.7a: whether the source of damage matches
/// `filter`: as it is now, or, once it has left the zone it was in (the
/// creature whose "when this dies, it deals damage" ability deals it, a
/// spell that left the stack), as it last existed.
fn source_matches(
    s: &GameState,
    filter: &crate::target::ObjectFilter,
    source: ObjectId,
    by: Asker,
) -> bool {
    // "A red spell" asks about the spell, not about a source of damage.
    if filter.zone != crate::target::FilterZone::Stack && colorless_source(s, source) {
        source_is(s, &asked_of_colorless(filter), source, by)
    } else {
        source_is(s, filter, source, by)
    }
}

/// `source_matches` with the source's own colors.
fn source_is(
    s: &GameState,
    filter: &crate::target::ObjectFilter,
    source: ObjectId,
    by: Asker,
) -> bool {
    if s.object(source).is_some() {
        targets::object_matches(s, filter, source, by)
    } else {
        targets::matches_now_or_last_known(s, filter, source, by)
    }
}

/// `source_matches` wherever the source is (rule 609.7c: "damage from
/// [sources]" isn't about one zone), except that a filter of the stack
/// ("damage a spell would deal", 615.10) asks for a spell: the source is
/// the spell resolving now, or one on the stack (112.1: an ability's
/// source is the object it came from, never a spell).
fn source_matches_anywhere(
    s: &GameState,
    filter: &crate::target::ObjectFilter,
    source: ObjectId,
    by: Asker,
) -> bool {
    if filter.zone == crate::target::FilterZone::Stack {
        let resolving_spell = s
            .resolving
            .as_ref()
            .is_some_and(|r| r.spell && r.source == source);
        let on_stack = s
            .stack
            .iter()
            .any(|e| e.is_spell() && e.source_object() == source);
        if !resolving_spell && !on_stack {
            return false;
        }
    }
    if filter.zone == crate::target::FilterZone::Stack {
        source_is(s, &in_any_zone(filter), source, by)
    } else {
        source_matches(s, &in_any_zone(filter), source, by)
    }
}

/// Rules 105.2c / 609.7: whether an effect makes `source` a colorless source
/// of damage (`StaticAbility::ColorlessDamageSources`), whatever its colors.
pub(crate) fn colorless_source(s: &GameState, source: ObjectId) -> bool {
    s.could_have_static(|st| matches!(st, StaticAbility::ColorlessDamageSources { .. }))
        && replacement::static_effects(s, None)
            .into_iter()
            .any(|(src, _, st)| {
                let by = Asker::new(src.controller, Some(src.id));
                matches!(st, StaticAbility::ColorlessDamageSources { what }
                    if source_is(s, &in_any_zone(&what), source, by))
            })
}

fn in_any_zone(filter: &crate::target::ObjectFilter) -> crate::target::ObjectFilter {
    let mut f = filter.clone();
    f.zone = crate::target::FilterZone::Any;
    f
}

/// `filter` as it reads of an object that's colorless whatever its colors:
/// what it asks of a color is answered for no colors (rule 105.2c), the rest
/// is unchanged.
pub(crate) fn asked_of_colorless(
    filter: &crate::target::ObjectFilter,
) -> crate::target::ObjectFilter {
    use crate::target::{Predicate, SharedQuality, SourceRelation};
    fn asked(p: &Predicate) -> Predicate {
        let never = || Predicate::AnyOf(vec![]);
        match p {
            Predicate::Color(_)
            | Predicate::Multicolored
            | Predicate::Source(SourceRelation::ChosenColor | SourceRelation::SecondChosenColor)
            | Predicate::Shares {
                quality: SharedQuality::Color,
                ..
            } => never(),
            Predicate::ColorCount { min, .. } => match min {
                Some(1..) => never(),
                _ => Predicate::Not(Box::new(never())),
            },
            Predicate::Not(inner) => Predicate::Not(Box::new(asked(inner))),
            Predicate::AnyOf(filters) => {
                Predicate::AnyOf(filters.iter().map(asked_of_colorless).collect())
            }
            other => other.clone(),
        }
    }
    let mut f = filter.clone();
    f.all = f.all.iter().map(asked).collect();
    f
}

/// Rules 615.10 / 615.7: how much of N (`n`) the static prevention
/// ability `ability` may still prevent of `source`'s damage to `target`:
/// its share when the controller divided N among the recipients, else
/// what this source's damage dealt at the same time hasn't used yet.
fn per_source_left(
    s: &GameState,
    ability: (ObjectId, usize),
    source: ObjectId,
    target: DamageTarget,
    n: u32,
) -> u32 {
    let used = |to: Option<DamageTarget>| -> u32 {
        s.static_prevented
            .iter()
            .filter(|p| {
                p.ability == ability
                    && p.source == source
                    && to.is_none_or(|to| p.recipient == to.as_target())
            })
            .map(|p| p.amount)
            .sum()
    };
    let divided = s.static_preventions.iter().any(|c| {
        (c.prevention, c.ability, c.source) == (ability.0, ability.1, source) && c.share.is_some()
    });
    match static_choice(s, ability, source, target).and_then(|c| c.share) {
        Some(share) => share.saturating_sub(used(Some(target))),
        None if divided => 0,
        None => n.saturating_sub(used(None)),
    }
}

/// The prevention and replacement effects that would modify `amount`
/// damage from `source` to `target` (rules 614.2 / 615.2: effects that
/// apply to damage from a source check that source).
fn damage_modifiers(
    s: &GameState,
    source: ObjectId,
    target: DamageTarget,
    combat: bool,
    amount: i32,
    next_time: &[NextTime],
) -> Vec<Applicable<DamageModifier>> {
    // Rule 614.7: damage that won't be dealt has nothing left to modify.
    if amount <= 0 {
        return vec![];
    }
    let target_object = match target {
        DamageTarget::Object(id) => Some(id),
        DamageTarget::Player(_) => None,
    };
    let target_player = match target {
        DamageTarget::Player(p) => Some(p),
        DamageTarget::Object(_) => None,
    };
    let mut out = vec![];
    // Rules 615.7-615.9 / 614.9: prevention and redirection shields.
    let shields = s
        .continuous_effects
        .iter()
        .filter_map(|e| match &e.kind {
            ContinuousEffectKind::PreventionShield(shield) => Some((e.timestamp, shield)),
            _ => None,
        })
        // Rule 615.8: or used up by other damage dealt at the same time.
        .chain(next_time.iter().map(|used| (used.timestamp, &used.shield)));
    for (timestamp, shield) in shields {
        if shield_applies(s, shield, source, target, combat) {
            out.push(Applicable {
                id: EffectId::Resolved(timestamp),
                timestamp,
                label: match shield.action {
                    crate::effect::ShieldAction::RedirectTo(_) => {
                        msg!("replacement-label-redirection-effect")
                    }
                    crate::effect::ShieldAction::Double => {
                        msg!("replacement-label-doubling-effect")
                    }
                    _ => msg!("replacement-label-prevention-shield"),
                },
                kind: DamageModifier::ResolvedShield(timestamp),
                side_effects: false,
            });
        }
    }
    // Rule 122.1c: shield counters create a single prevention effect.
    if let Some(id) = target_object
        && let Some(obj) = s.object(id)
        && obj.counter(&crate::object::CounterKind::shield()) > 0
    {
        out.push(Applicable {
            id: EffectId::ShieldCounters(id),
            timestamp: obj.counter_timestamp(&crate::object::CounterKind::shield()),
            label: msg!("replacement-label-shield-counter", card = obj.name_arg()),
            kind: DamageModifier::ShieldCounter(id),
            side_effects: false,
        });
    }
    // Rules 702.16b / 702.16e: protection prevents damage from matching
    // sources.
    if let Some(id) = target_object
        && targets::protected_from_damage_by(s, id, source)
        && let Some(obj) = s.object(id)
    {
        out.push(Applicable {
            id: EffectId::Protection(id),
            timestamp: obj.timestamp,
            label: msg!("replacement-label-protection", card = obj.name_arg()),
            kind: DamageModifier::PREVENT_ALL,
            side_effects: false,
        });
    }
    for (src, index, st) in replacement::static_effects(s, None) {
        // Rules 615.5 / 510.2: a prevention with an additional effect that
        // already applied to damage dealt to this at the same time applies
        // to the rest of that damage too, as one event, whether or not it
        // would apply to it on its own ("while it has a +1/+1 counter").
        let applied_at_once = s
            .prevented_at_once
            .iter()
            .any(|p| p.effect == (src.id, index) && p.to == target.as_target());
        let kind = match st {
            // Rule 702.16e: a player with protection from [quality] ("you
            // have protection from the chosen card name"): damage from a
            // source of that quality is prevented.
            StaticAbility::YouHave(ability)
                if target == DamageTarget::Player(src.controller)
                    && matches!(&*ability, crate::ability::Ability::ProtectionFrom(from)
                    if source_matches_anywhere(
                        s,
                        &in_any_zone(from),
                        source,
                        Asker::new(src.controller, Some(src.id)),
                    )) =>
            {
                DamageModifier::Prevent(Prevented::All, None)
            }
            // Rule 615.1a: "prevent all [combat] damage that would be dealt
            // [to filter] [to players] [by filter]"; 615.10: "prevent N of
            // that damage"; 609.7c: sources wherever they are.
            StaticAbility::Prevent {
                combat: kind,
                to,
                to_player,
                from,
                amount: how,
                then,
            } if kind.is_none_or(|k| k == combat)
                && (applied_at_once
                    || prevent_recipient_ok(s, src, to.as_ref(), to_player, target))
                && prevent_source_ok(s, src, from.as_ref(), source, target) =>
            {
                // Rules 615.1 / 616.1: "you may prevent" applies only to
                // the damage its controller chose to have it apply to.
                let (optional, inner) = how.unwrapped();
                if optional
                    && !static_choice(s, (src.id, index), source, target).is_some_and(|c| c.applies)
                {
                    continue;
                }
                let how = match inner.clone() {
                    // Rule 615.10: N of all this source's damage to what it
                    // protects, as divided (615.7) or in the order dealt.
                    PreventionAmount::NPerSource(n) => {
                        let n = s.evaluate_amount(&n, src.controller, Some(src.id)).max(0) as u32;
                        Prevented::OfSource {
                            left: per_source_left(s, (src.id, index), source, target, n),
                            ability: (src.id, index),
                        }
                    }
                    PreventionAmount::Optional(_) => continue,
                    PreventionAmount::All => Prevented::All,
                    PreventionAmount::AllIfAtMost(n) => {
                        if amount > s.evaluate_amount(&n, src.controller, Some(src.id)) {
                            continue;
                        }
                        Prevented::All
                    }
                    PreventionAmount::N(n) => Prevented::Some(
                        s.evaluate_amount(&n, src.controller, Some(src.id)).max(0) as u32,
                    ),
                    PreventionAmount::AllBut(n) => Prevented::AllBut(n),
                    PreventionAmount::HalfRoundedUp => Prevented::HalfRoundedUp,
                    PreventionAmount::OnePerCounter(counter) => match target_object {
                        Some(id) => Prevented::OnePerCounter(id, counter),
                        None => continue,
                    },
                };
                // "If a source would deal damage" (`from`) applies to each
                // source's damage; "if damage would be dealt to [it]" once
                // to all of it dealt at the same time (510.2).
                let at_once = from.is_none().then_some(index);
                DamageModifier::Prevent(
                    how,
                    then.map(|effect| PreventThen {
                        effect,
                        controller: src.controller,
                        source: src.id,
                        at_once,
                    }),
                )
            }
            // Rule 614.1a: "if [a source] would deal damage [to an opponent
            // or a permanent an opponent controls], it deals double that
            // damage instead".
            // "... it deals that much damage plus N instead".
            // "If damage would be dealt to [this], instead that damage is
            // dealt, but [effect]": the effect, then the event (614.1a).
            StaticAbility::Replace {
                event,
                instead:
                    instead @ (Instead::Double
                    | Instead::Triple
                    | Instead::Plus(_)
                    | Instead::RaiseTo(_)
                    | Instead::LowerTo(_)
                    | Instead::SetTo(_)
                    | Instead::Half { .. }
                    | Instead::EffectThenEvent(_)
                    | Instead::Effect(_)),
            } if damage_event_is(
                s,
                &event,
                source,
                target,
                combat,
                Asker::new(src.controller, Some(src.id)),
                false,
            ) =>
            {
                match instead {
                    Instead::Plus(_) => {
                        DamageModifier::Plus(instead.evaluated(s, src.controller, src.id).plus_n())
                    }
                    Instead::EffectThenEvent(effect) => {
                        DamageModifier::EffectFirst(effect, src.controller, src.id)
                    }
                    Instead::Effect(effect) => {
                        DamageModifier::EffectInstead(effect, src.controller, src.id)
                    }
                    Instead::Triple => DamageModifier::Triple,
                    // Rules 614.1a / 107.1a: "half that damage, rounded
                    // down / up, instead" (not prevention).
                    Instead::Half { round_up } => DamageModifier::Half(round_up),
                    // Rule 614.1a: only damage less than N is raised.
                    Instead::RaiseTo(n) => {
                        let n = s.evaluate_amount(&n, src.controller, Some(src.id));
                        if amount >= n {
                            continue;
                        }
                        DamageModifier::SetTo(n)
                    }
                    // Rule 614.1a: only damage more than N is lowered.
                    Instead::LowerTo(n) => {
                        let n = s.evaluate_amount(&n, src.controller, Some(src.id)).max(0);
                        if amount <= n {
                            continue;
                        }
                        DamageModifier::SetTo(n)
                    }
                    // Rule 614.1a: whatever it was.
                    Instead::SetTo(n) => DamageModifier::SetTo(
                        s.evaluate_amount(&n, src.controller, Some(src.id)).max(0),
                    ),
                    _ => DamageModifier::Double,
                }
            }
            _ => continue,
        };
        out.push(Applicable::of_static(src, index, kind));
    }
    // Which effects do more than change the amount, so that another order
    // of them can't be tried out (rule 616.1e, `replacement::apply_all`):
    // shields are used up, effects performed, counters removed, life
    // gained, and prevented damage to a player is an event of its own
    // (615.13).
    for a in &mut out {
        a.side_effects = match &a.kind {
            DamageModifier::Double
            | DamageModifier::Triple
            | DamageModifier::Half(_)
            | DamageModifier::Plus(_)
            | DamageModifier::SetTo(_) => false,
            DamageModifier::Prevent(
                Prevented::All
                | Prevented::Some(_)
                | Prevented::AllBut(_)
                | Prevented::HalfRoundedUp,
                None,
            ) => target_player.is_some(),
            _ => true,
        };
    }
    out
}

/// Rules 120.3 / 702.80a: the keywords damage from `source` is dealt as
/// though its source had (`StaticAbility::DamageDealtAsThoughSourceHad`).
/// Rule 702.90b: or, for damage dealt to the player `to`, the keywords
/// damage dealt to them is.
fn as_though_source_had(s: &GameState, source: ObjectId, to: Option<PlayerId>) -> Vec<Keyword> {
    let _layers = s.layer_session();
    let mut out = vec![];
    for src in s.static_sources() {
        for st in s.active_statics(src) {
            if let StaticAbility::DamageDealtAsThoughSourceHad {
                keyword,
                from,
                to: recipient,
            } = st
                && recipient
                    .is_none_or(|who| to.is_some_and(|p| GameState::who_ok(who, p, src.controller)))
                && from.as_ref().is_none_or(|f| {
                    crate::engine::targets::object_matches(
                        s,
                        f,
                        source,
                        Asker::new(src.controller, Some(src.id)),
                    )
                })
            {
                out.push(keyword);
            }
        }
    }
    out
}

/// Rule 615.12: whether damage from `source` to `target` can't be
/// prevented (`StaticAbility::DamageCantBePrevented`, a permanent's or for
/// the turn, 613.11).
fn damage_cant_be_prevented(
    s: &GameState,
    source: ObjectId,
    target: DamageTarget,
    combat: bool,
) -> bool {
    s.static_sources().any(|src| {
        let by = Asker::new(src.controller, Some(src.id));
        s.active_statics(src).iter().any(|st| {
            matches!(st, StaticAbility::DamageCantBePrevented { from, to, combat_only, .. }
                // Rule 120.2a: combat damage, or all of it (120.2).
                if (combat || !combat_only)
                    && damage_between(s, source, target, from.as_ref(), to.as_ref(), by))
        })
    })
}

/// Rules 101.2 / 614.9: whether damage from `source` to `target` can't be
/// dealt instead to another permanent or player.
fn damage_is_fixed(s: &GameState, source: ObjectId, target: DamageTarget) -> bool {
    s.static_sources().any(|src| {
        let by = Asker::new(src.controller, Some(src.id));
        s.active_statics(src).iter().any(|st| {
            matches!(st, StaticAbility::DamageCantBePrevented { from, to, or_redirected: true, .. }
                if damage_between(s, source, target, from.as_ref(), to.as_ref(), by))
        })
    })
}

/// Whether damage from `source` to `target` is by one of `from` to one of
/// `to` (each anything when unsaid), judged as it would be dealt.
fn damage_between(
    s: &GameState,
    source: ObjectId,
    target: DamageTarget,
    from: Option<&crate::target::ObjectFilter>,
    to: Option<&crate::target::ObjectFilter>,
    by: Asker,
) -> bool {
    from.is_none_or(|f| source_matches(s, f, source, by))
        && to.is_none_or(|f| {
            target
                .object()
                .is_some_and(|id| targets::object_matches(s, f, id, by))
        })
}

/// Rule 614.1a: whether damage from `source` to `target` is what `event`
/// names, for the ability `by` asks for. `anywhere` (609.7c): the source is
/// matched wherever it is.
fn damage_event_is(
    s: &GameState,
    event: &ProposedEvent,
    source: ObjectId,
    target: DamageTarget,
    combat: bool,
    by: Asker,
    anywhere: bool,
) -> bool {
    let ProposedEvent::DamageDealt {
        source: from,
        opponents_only,
        combat: kind,
        to,
        to_player,
    } = event
    else {
        return false;
    };
    let whose = match target {
        DamageTarget::Player(p) => Some(p),
        DamageTarget::Object(id) => s.object(id).map(|o| o.controller),
    };
    kind.is_none_or(|k| k == combat)
        && (!opponents_only || whose.is_some_and(|p| p != by.controller))
        // "To [a permanent] or [a player]": what's dealt the damage is one
        // of them (anything, if neither is named).
        && match (target, to, to_player) {
            (_, None, None) => true,
            (DamageTarget::Object(id), Some(f), _) => targets::object_matches(s, f, id, by),
            (DamageTarget::Player(p), _, Some(who)) => {
                let who = by.source.map_or(*who, |src| who.for_source(s, src));
                GameState::who_ok(who, p, by.controller)
            }
            _ => false,
        }
        && (*from == ObjectFilter::in_zone(FilterZone::Any)
            || if anywhere {
                source_matches_anywhere(s, from, source, by)
            } else {
                source_matches(s, from, source, by)
            })
}

/// Rule 614.9: whether damage can be redirected to `to`: a creature,
/// planeswalker or battle on the battlefield, or a player in the game.
fn can_be_dealt_damage(s: &GameState, to: crate::target::Target) -> bool {
    match to {
        crate::target::Target::Object(id) => {
            s.object(id).is_some_and(|o| o.is_on_battlefield())
                && s.characteristics_arc(id).is_some_and(|c| {
                    c.is_creature()
                        || c.has_type(CardType::Planeswalker)
                        || c.has_type(CardType::Battle)
                })
        }
        crate::target::Target::Player(p) => s.player(p).in_game(),
        crate::target::Target::Unchosen => false,
    }
}

/// Applies one prevention or replacement effect to a damage event.
fn modify_damage(
    s: &mut GameState,
    source: ObjectId,
    target: DamageTarget,
    combat: bool,
    amount: &mut i32,
    modifier: DamageModifier,
    batch: &std::cell::RefCell<Applied>,
) -> (Option<(DamageTarget, i32)>, i32) {
    let target_name = target_arg(s, target);
    let before = *amount;
    let mut redirected = 0;
    let mut redirect = None;
    let unpreventable = damage_cant_be_prevented(s, source, target, combat);
    // Rule 615.12: prevention effects still apply to damage that can't be
    // prevented, but prevent none of it and don't use up shields; 615.12a:
    // each applies to the event once (`apply_all`).
    let log_unpreventable = |s: &mut GameState| {
        s.log(msg!(
            "log-damage-cant-be-prevented",
            source = s.name_arg(source),
            target = target_name.clone()
        ))
    };
    match modifier {
        DamageModifier::Prevent(how, then) => {
            // The damage the effect applies to: what it prevents, or would
            // if the damage could be prevented.
            let applied = how.of(s, *amount);
            if unpreventable {
                log_unpreventable(s);
            } else {
                *amount -= applied;
                s.log(msg!(
                    "log-some-damage-prevented",
                    amount = applied,
                    source = s.name_arg(source),
                    target = target_name.clone()
                ));
            }
            // "Remove a [kind] counter from it and prevent that 1 damage";
            // rule 615.12: the counters are removed even when the damage
            // can't be prevented.
            // Rule 615.10: what's left of N for this source's other
            // damage at the same time.
            if let Prevented::OfSource { ability, .. } = &how
                && !unpreventable
                && applied > 0
            {
                s.static_prevented.push(crate::state::StaticPrevented {
                    ability: *ability,
                    source,
                    recipient: target.as_target(),
                    amount: applied as u32,
                });
            }
            if let Prevented::OnePerCounter(id, kind) = &how {
                // The prevention effect's controller removes them.
                let by = s.object(*id).map(|o| o.controller);
                crate::engine::resolve::remove_counters(s, *id, kind, applied as u32, by);
            }
            // Rules 615.5 / 615.12: the additional effect of a static
            // prevention ability, "that many" being the damage it applies
            // to (prevented, or unpreventable: it still happens); 510.2:
            // once all the damage dealt at the same time is (`dealt_at_once`)
            // when it applies once to all of it.
            match then {
                Some(PreventThen {
                    effect,
                    controller,
                    source: src,
                    at_once: Some(index),
                }) => {
                    let to = target.as_target();
                    match s
                        .prevented_at_once
                        .iter_mut()
                        .find(|p| p.effect == (src, index) && p.to == to)
                    {
                        Some(p) => {
                            p.amount += applied;
                            p.prevented += if unpreventable { 0 } else { applied };
                        }
                        None => s.prevented_at_once.push(crate::state::PreventedAtOnce {
                            effect: (src, index),
                            to,
                            controller,
                            then: *effect,
                            amount: applied,
                            prevented: if unpreventable { 0 } else { applied },
                        }),
                    }
                }
                Some(PreventThen {
                    effect,
                    controller,
                    source: src,
                    at_once: None,
                }) => {
                    let mut ctx = crate::state::ResolutionContext::new(controller, src);
                    // Rule 615.5: "the source's controller ...": the source
                    // of the prevented damage (judged as it last existed if
                    // it has left its zone), and what it would have been
                    // dealt to.
                    ctx.roles = crate::state::Roles {
                        object: Some(crate::target::Target::Object(source)),
                        player: match target.as_target() {
                            crate::target::Target::Player(p) => Some(p),
                            _ => None,
                        },
                        other: Some(target.as_target()),
                    };
                    ctx.event_amount = applied;
                    // Rule 615.12: none of unpreventable damage is prevented.
                    ctx.prevented = if unpreventable { 0 } else { applied };
                    batch.borrow_mut().follow_ups.push((*effect, ctx));
                }
                None => {}
            }
        }
        // Rule 122.1c: a shield counter is removed as it prevents the
        // damage; rule 615.12: that happens even when the damage can't be
        // prevented.
        DamageModifier::ShieldCounter(id) => {
            crate::engine::resolve::remove_counters(
                s,
                id,
                &crate::object::CounterKind::shield(),
                1,
                None,
            );
            if unpreventable {
                log_unpreventable(s);
            } else {
                s.log(msg!(
                    "log-damage-prevented",
                    source = s.name_arg(source),
                    target = target_name.clone()
                ));
                *amount = 0;
            }
        }
        DamageModifier::ResolvedShield(timestamp) => {
            redirect = resolved_shield(s, source, target, amount, timestamp, unpreventable, batch);
            redirected = redirect.map_or(0, |(_, n)| n);
        }
        DamageModifier::EffectInstead(effect, controller, src) => {
            // Rule 614.1a: the damage isn't dealt; the effect happens
            // instead (120.3: so none of damage's results).
            s.log(msg!(
                "log-damage-replaced",
                source = s.name_arg(source),
                target = target_name.clone(),
                amount = *amount
            ));
            let mut ctx = crate::state::ResolutionContext::new(controller, src);
            ctx.roles = crate::state::Roles::about(target.as_target());
            ctx.event_amount = *amount;
            *amount = 0;
            crate::engine::resolve::execute_replacement(s, &effect, &ctx);
        }
        DamageModifier::EffectFirst(effect, controller, src) => {
            // Rule 614.1a: the event is replaced by the effect followed by
            // the damage itself, unchanged.
            let ctx = crate::state::ResolutionContext::new(controller, src);
            crate::engine::resolve::execute_replacement(s, &effect, &ctx);
        }
        DamageModifier::Plus(n) => {
            // Rule 107.1b: "that much damage minus N" is never less than 0.
            *amount = (*amount + n).max(0);
            s.log(if n < 0 {
                msg!(
                    "log-damage-instead",
                    source = s.name_arg(source),
                    amount = *amount
                )
            } else {
                msg!(
                    "log-damage-plus",
                    source = s.name_arg(source),
                    n = n,
                    amount = *amount
                )
            });
        }
        // Rule 701.10g: doubling damage is a replacement effect.
        DamageModifier::Double => {
            *amount *= 2;
            s.log(msg!(
                "log-damage-double",
                source = s.name_arg(source),
                amount = *amount
            ));
        }
        // Rule 614.1a: so is raising it to a minimum or lowering it to a
        // maximum.
        DamageModifier::SetTo(n) => {
            *amount = n;
            s.log(msg!(
                "log-damage-instead",
                source = s.name_arg(source),
                amount = *amount
            ));
        }
        // Rules 614.1a / 107.1a: so is halving it.
        DamageModifier::Half(round_up) => {
            *amount = if round_up {
                (*amount + 1) / 2
            } else {
                *amount / 2
            };
            s.log(msg!(
                "log-damage-instead",
                source = s.name_arg(source),
                amount = *amount
            ));
        }
        // Rule 614.1a: so is tripling it.
        DamageModifier::Triple => {
            *amount *= 3;
            s.log(msg!(
                "log-damage-triple",
                source = s.name_arg(source),
                amount = *amount
            ));
        }
    }
    // Rule 615.13: what this effect prevented (damage redirected
    // elsewhere isn't prevented, 614.9).
    (redirect, before - *amount - redirected)
}

/// Rules 615.7-615.9 / 614.9 / 615.5: applies the resolved shield with this
/// timestamp to `amount` damage from `source` to `target`; returns where
/// the shield redirected how much of it, if anywhere.
fn resolved_shield(
    s: &mut GameState,
    source: ObjectId,
    target: DamageTarget,
    amount: &mut i32,
    timestamp: u64,
    unpreventable: bool,
    batch: &std::cell::RefCell<Applied>,
) -> Option<(DamageTarget, i32)> {
    use crate::effect::ShieldAction;
    // `None`: one that other damage dealt at the same time used up (615.8).
    let pos = s
        .continuous_effects
        .iter()
        .position(|e| e.timestamp == timestamp);
    let shield = match pos.map(|pos| &s.continuous_effects[pos].kind) {
        Some(ContinuousEffectKind::PreventionShield(shield)) => shield.clone(),
        Some(_) => return None,
        None => batch
            .borrow()
            .next_time
            .iter()
            .find(|used| used.timestamp == timestamp)
            .map(|used| used.shield.clone())?,
    };
    let target_name = target_arg(s, target);
    let source_name = s.name_arg(source);
    let prevention = matches!(
        shield.action,
        ShieldAction::Prevent | ShieldAction::PreventAllBut(_) | ShieldAction::PreventHalf
    );
    // Rule 615.12: damage that can't be prevented doesn't use up a
    // prevention shield (a redirection isn't prevention).
    if prevention && unpreventable {
        s.log(msg!(
            "log-damage-cant-be-prevented",
            source = source_name.clone(),
            target = target_name.clone()
        ));
        return None;
    }
    // Rule 614.9: a redirection to something that can't be dealt damage
    // any more does nothing.
    let redirect_to = match shield.action {
        // Rules 109.4 / 113.7a: the source's controller, as it is or last
        // existed.
        ShieldAction::RedirectTo(crate::effect::DamageTo::ItsController) => Some(
            crate::target::Target::Player(s.last_known_object(source)?.controller),
        ),
        ShieldAction::RedirectTo(_) => match shield.redirect_to {
            Some(to) if can_be_dealt_damage(s, to) => Some(to),
            _ => return None,
        },
        _ => None,
    };
    let applicable = match shield.action {
        ShieldAction::PreventAllBut(n) => (*amount - n as i32).max(0),
        // Rule 107.1a.
        ShieldAction::PreventHalf => (*amount).max(0) / 2,
        // Rule 615.7: as much of this damage as the shielded player chose
        // (614.9: a redirection shield's too).
        ShieldAction::Prevent | ShieldAction::RedirectTo(_) if shield.amount.is_some() => {
            divided(s, timestamp, source, target, (*amount).max(0))
        }
        _ => (*amount).max(0),
    };
    // Rule 615.7: a shield for "the next N damage" applies to up to what's
    // left of it.
    let applied = shield
        .amount
        .map_or(applicable, |left| (left as i32).min(applicable));
    let used_up = match shield.amount {
        Some(left) => {
            let left = left - applied as u32;
            if let Some(pos) = pos
                && let ContinuousEffectKind::PreventionShield(sh) =
                    &mut s.continuous_effects[pos].kind
            {
                sh.amount = Some(left);
            }
            left == 0
        }
        None => false,
    };
    // Rule 615.8: "the next time": this instance used it up, all the damage
    // dealt at the same time being that instance.
    if (shield.next_only || used_up)
        && let Some(pos) = pos
    {
        s.continuous_effects.remove(pos);
    }
    if shield.next_only {
        let used = &mut batch.borrow_mut().next_time;
        match used.iter_mut().find(|used| used.timestamp == timestamp) {
            Some(used) => used.applied += applied,
            None => used.push(NextTime {
                timestamp,
                shield: shield.clone(),
                source,
                applied,
            }),
        }
    }
    let mut redirected = None;
    match redirect_to {
        None if prevention => {
            *amount -= applied;
            s.log(msg!(
                "log-some-damage-prevented",
                amount = applied,
                source = source_name.clone(),
                target = target_name.clone()
            ));
            // Rule 615.5: what this shield prevented ("prevented this way").
            if applied > 0
                && let Some(origin) = shield.origin
            {
                triggers::fire(
                    s,
                    GameEvent::ShieldPrevented {
                        origin,
                        amount: applied,
                        source: Some(source),
                    },
                );
            }
        }
        // Rule 614.1a: the damage is replaced by the shield's effect (below):
        // none of it is dealt, and none is prevented.
        None if shield.action == ShieldAction::Replaced => {
            *amount -= applied;
            s.log(msg!(
                "log-damage-replaced",
                amount = applied,
                source = source_name.clone(),
                target = target_name.clone()
            ));
        }
        // Rules 614.1a / 701.10g: as much again as it applies to.
        None if shield.action == ShieldAction::Double => {
            *amount += applied;
            s.log(msg!(
                "log-damage-double",
                source = source_name.clone(),
                amount = *amount
            ));
        }
        None => {}
        Some(to) => {
            // Rule 614.9: the same damage is dealt to the other recipient
            // instead (a modified event, to which other effects apply).
            *amount -= applied;
            let to = match to {
                crate::target::Target::Object(id) => DamageTarget::Object(id),
                crate::target::Target::Player(p) => DamageTarget::Player(p),
                crate::target::Target::Unchosen => return None,
            };
            s.log(msg!(
                "log-some-damage-redirected",
                amount = applied,
                source = source_name.clone(),
                target = target_name.clone(),
                to = target_arg(s, to)
            ));
            // Dealt as a modified event of its own (`modify_event`).
            redirected = Some((to, applied));
        }
    }
    // Rule 615.5: the rest of the effect happens right afterwards; for "the
    // next time", once for all the damage dealt at the same time
    // (`deal_simultaneously`).
    if !shield.next_only {
        let then = shield_follow_up(&shield, source, applied);
        batch.borrow_mut().follow_ups.extend(then);
    }
    redirected
}

/// Rule 615.5: the additional effect, if any, of a shield that applied to
/// `applied` damage from `source`, for the shield's controller with its source
/// as "this"; the damage's source is `Objects::Triggering`.
fn shield_follow_up(
    shield: &crate::state::PreventionShield,
    source: ObjectId,
    applied: i32,
) -> Option<(Effect, crate::state::ResolutionContext)> {
    let then = shield.then.as_deref().filter(|_| applied > 0)?;
    let mut ctx =
        crate::state::ResolutionContext::new(shield.controller, shield.origin.unwrap_or(source));
    ctx.targets = shield.targets.clone();
    ctx.roles = crate::state::Roles::about(crate::target::Target::Object(source));
    ctx.damage_source = Some(source);
    ctx.event_amount = applied;
    Some((then.clone(), ctx))
}

/// Rule 119.3: gain life, with "plus 1 instead" replacement effects
/// (614.1a) and "whenever you gain life" triggers (119.9).
/// `source` is what caused the gain (rule 119.9 "whenever a source causes
/// [a player] to gain life"): the resolving spell or ability's source, or
/// the source of lifelink damage (120.3f, 702.15b). `cause` is the
/// controller of the spell or ability whose effect gains the life (`None`
/// for lifelink: the damage causes it).
pub(crate) fn gain_life(
    s: &mut GameState,
    p: PlayerId,
    n: i32,
    source: Option<crate::ids::ObjectId>,
    cause: Option<PlayerId>,
) -> i32 {
    // Rules 107.1b / 119.10: gaining 0 or less life is no life-gain event,
    // so "if you would gain life" effects don't apply. Rule 614.17:
    // "players can't gain life" isn't a replacement effect,
    // and (614.17a) like one it is checked as the life would be gained;
    // 614.17c: an event that can't happen isn't modified by replacement
    // effects either.
    // Rule 119.7: a player whose life total can't change can't gain life.
    if n <= 0 || s.cant_gain_life(p) {
        return 0;
    }
    // Rule 614.1a: "you gain that much plus N / twice that much instead",
    // in the order of rule 616.1.
    let mut n = n;
    replacement::apply_all(
        s,
        &mut n,
        p,
        crate::target::Target::Player(p),
        |s, n| {
            msg!(
                "replacement-event-gain-life",
                player = s.player_arg(p),
                amount = *n
            )
        },
        |s, n| {
            if *n <= 0 {
                return vec![];
            }
            replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::LifeGained { .. })
            })
            .into_iter()
            .filter_map(|(src, index, st)| match st {
                StaticAbility::Replace {
                    event:
                        ProposedEvent::LifeGained {
                            who,
                            own_spell_or_ability,
                        },
                    instead: instead @ (Instead::Double | Instead::Plus(_) | Instead::Effect(_)),
                } if GameState::who_ok(who.for_source(s, src.id), p, src.controller)
                        // Rule 119.3: "a spell or ability would cause its
                        // controller to gain life".
                        && (!own_spell_or_ability || cause == Some(p)) =>
                {
                    let instead = instead.evaluated(s, src.controller, src.id);
                    // An effect instead happens as it applies.
                    let side_effects = matches!(instead, Instead::Effect(_));
                    Some(
                        Applicable::of_static(src, index, (instead, src.controller, src.id))
                            .with_side_effects(side_effects),
                    )
                }
                _ => None,
            })
            .collect()
        },
        |s, n, (instead, controller, source)| match instead {
            Instead::Double => *n *= 2,
            Instead::Plus(_) => *n += instead.plus_n(),
            // Rule 614.1a: "[effect] instead": no life is gained; the effect
            // happens for the replacement's controller, "that player" being
            // the one who would have gained the life and "that much" the
            // amount (`Amount::EventAmount`).
            Instead::Effect(effect) => {
                s.log(msg!(
                    "log-life-gain-replaced",
                    player = s.player_arg(p),
                    amount = *n
                ));
                let mut ctx = crate::state::ResolutionContext::new(controller, source);
                ctx.that_player = Some(p);
                ctx.event_amount = *n;
                *n = 0;
                crate::engine::resolve::execute_replacement(s, &effect, &ctx);
            }
            _ => {}
        },
    );
    if n <= 0 {
        return 0;
    }
    s.player_mut(p).life += n;
    s.log(msg!(
        "log-gains-life",
        player = s.player_arg(p),
        amount = n,
        life = s.player(p).life
    ));
    triggers::fire(
        s,
        crate::event::GameEvent::LifeGained {
            player: p,
            amount: n,
            source,
        },
    );
    n
}

/// Rule 119.4: `p` pays `n` life (the caller has checked they can: no more
/// than their life total). Paying life is losing it, unless a replacement
/// effect replaces the payment (614.1a: "if you would pay life ...,
/// [effect] instead", `ProposedEvent::LifePaid`). Returns the life lost.
pub(crate) fn pay_life(s: &mut GameState, p: PlayerId, n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    let mut n = n;
    replacement::apply_all(
        s,
        &mut n,
        p,
        crate::target::Target::Player(p),
        |s, n| {
            msg!(
                "replacement-event-pay-life",
                player = s.player_arg(p),
                amount = *n
            )
        },
        |s, n| {
            if *n <= 0 {
                return vec![];
            }
            replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::LifePaid { .. })
            })
            .into_iter()
            .filter_map(|(src, index, st)| match st {
                StaticAbility::Replace {
                    event: ProposedEvent::LifePaid { who, condition },
                    instead: instead @ Instead::Effect(_),
                } if GameState::who_ok(who.for_source(s, src.id), p, src.controller)
                    && condition.as_ref().is_none_or(|c| {
                        let mut ctx = crate::state::ResolutionContext::new(src.controller, src.id);
                        ctx.event_amount = *n;
                        crate::engine::resolve::condition_holds_with(s, c, &ctx)
                    }) =>
                {
                    Some(
                        Applicable::of_static(src, index, (instead, src.controller, src.id))
                            .with_side_effects(true),
                    )
                }
                _ => None,
            })
            .collect()
        },
        |s, n, (instead, controller, source)| {
            // Rule 614.1a: "[effect] instead": no life is paid; the effect
            // happens for the replacement's controller, "that player" being
            // the payer and "that many" the life (`Amount::EventAmount`).
            if let Instead::Effect(effect) = instead {
                s.log(msg!(
                    "log-life-payment-replaced",
                    player = s.player_arg(p),
                    amount = *n
                ));
                let mut ctx = crate::state::ResolutionContext::new(controller, source);
                ctx.that_player = Some(p);
                ctx.event_amount = *n;
                *n = 0;
                crate::engine::resolve::execute_replacement(s, &effect, &ctx);
            }
        },
    );
    // Rule 119.4: paying life is losing it, recorded as paid.
    lose_life_as(s, p, n, true, None)
}

/// Rule 119.3: lose life, with "they lose twice that much life instead"
/// replacement effects (614.1a) and "whenever an opponent loses life"
/// triggers; `cause`: the controller of the spell or ability causing it.
pub(crate) fn lose_life(s: &mut GameState, p: PlayerId, n: i32, cause: PlayerId) -> i32 {
    lose_life_as(s, p, n, false, Some(cause))
}

/// Rules 729.1 / 729.1a: `p` loses 1 life from radiation.
pub(crate) fn lose_life_from_radiation(s: &mut GameState, p: PlayerId) {
    let n = lose_life_without_event(s, p, 1, true);
    life_lost(s, p, n, false, None);
}

fn lose_life_as(
    s: &mut GameState,
    p: PlayerId,
    n: i32,
    paid: bool,
    cause: Option<PlayerId>,
) -> i32 {
    let n = lose_life_without_event(s, p, n, false);
    life_lost(s, p, n, paid, cause);
    n
}

/// Rule 119.3: `p` lost `n` life, if any.
fn life_lost(s: &mut GameState, p: PlayerId, n: i32, paid: bool, cause: Option<PlayerId>) {
    if n > 0 {
        triggers::fire(
            s,
            crate::event::GameEvent::LifeLost {
                player: p,
                amount: n,
                paid,
                cause,
            },
        );
    }
}

/// Rule 119.3: `p` loses `n` life (after the effects modifying it), without
/// the `LifeLost` event, which the caller fires: damage's, once for all the
/// damage dealt at the same time; `radiation`: life lost from radiation
/// (729.1a). Returns the life lost.
fn lose_life_without_event(s: &mut GameState, p: PlayerId, n: i32, radiation: bool) -> i32 {
    // Rule 119.8: nor lose it (damage is still dealt, 120.3a).
    if n <= 0 || s.cant_lose_life(p) {
        return 0;
    }
    // Rule 614.1a: "twice that much / that much plus N instead", in the
    // order of rule 616.1.
    let mut n = n;
    replacement::apply_all(
        s,
        &mut n,
        p,
        crate::target::Target::Player(p),
        |s, n| {
            msg!(
                "replacement-event-lose-life",
                player = s.player_arg(p),
                amount = *n
            )
        },
        |s, n| {
            if *n <= 0 {
                return vec![];
            }
            let to_zero = s.player(p).life - *n <= 0;
            replacement::static_replacements(s, None, |e| {
                matches!(
                    e,
                    ProposedEvent::LifeLost { .. }
                        | ProposedEvent::LifeLostFromRadiation { .. }
                        | ProposedEvent::LifeReducedToZeroOrLess { .. }
                )
            })
            .into_iter()
            .filter_map(|(src, index, st)| match st {
                StaticAbility::Replace {
                    event:
                        ProposedEvent::LifeLost {
                            who,
                            from_damage: false,
                        },
                    instead: instead @ (Instead::Double | Instead::Plus(_)),
                } if GameState::who_ok(who.for_source(s, src.id), p, src.controller) => {
                    let instead = instead.evaluated(s, src.controller, src.id);
                    Some(Applicable::of_static(
                        src,
                        index,
                        (instead, src.controller, src.id),
                    ))
                }
                // Rule 729.1a: "gain life rather than lose life from
                // radiation".
                StaticAbility::Replace {
                    event: ProposedEvent::LifeLostFromRadiation { who },
                    instead: instead @ Instead::Effect(_),
                } if radiation
                    && GameState::who_ok(who.for_source(s, src.id), p, src.controller) =>
                {
                    Some(
                        Applicable::of_static(src, index, (instead, src.controller, src.id))
                            .with_side_effects(true),
                    )
                }
                // Rules 614.1a / 119.3: "if your life total would be
                // reduced to 0 or less, instead ...".
                StaticAbility::Replace {
                    event: ProposedEvent::LifeReducedToZeroOrLess { who },
                    instead: instead @ Instead::Effect(_),
                } if to_zero && GameState::who_ok(who.for_source(s, src.id), p, src.controller) => {
                    Some(
                        Applicable::of_static(src, index, (instead, src.controller, src.id))
                            .with_side_effects(true),
                    )
                }
                _ => None,
            })
            .collect()
        },
        |s, n, (instead, controller, source)| match instead {
            Instead::Double => *n *= 2,
            Instead::Plus(_) => *n += instead.plus_n(),
            // None of it is lost; the effect happens instead.
            Instead::Effect(effect) => {
                s.log(msg!(
                    "log-life-loss-replaced",
                    player = s.player_arg(p),
                    amount = *n
                ));
                let mut ctx = crate::state::ResolutionContext::new(controller, source);
                ctx.that_player = Some(p);
                ctx.event_amount = *n;
                *n = 0;
                crate::engine::resolve::execute_replacement(s, &effect, &ctx);
            }
            _ => {}
        },
    );
    if n <= 0 {
        return 0;
    }
    s.player_mut(p).life -= n;
    s.log(msg!(
        "log-loses-life",
        player = s.player_arg(p),
        amount = n,
        life = s.player(p).life
    ));
    n
}

/// What damage is dealt to, as the log names it.
fn target_arg(s: &GameState, target: DamageTarget) -> Arg {
    match target {
        DamageTarget::Player(p) => s.player_arg(p),
        DamageTarget::Object(id) => s.name_arg(id),
    }
}

/// Rules 120.6 / 704.5g: whether lethal damage to `id` is judged by its
/// power rather than its toughness (`StaticAbility::LethalDamageByPower`).
pub(crate) fn lethal_damage_by_power(s: &GameState, id: ObjectId) -> bool {
    use crate::ability::StaticAbility;
    if !s.could_have_static(|st| matches!(st, StaticAbility::LethalDamageByPower { .. })) {
        return false;
    }
    let _layers = s.layer_session();
    s.static_sources().any(|src| {
        s.active_statics(src).iter().any(|st| {
            matches!(st, crate::ability::StaticAbility::LethalDamageByPower { filter }
                if crate::engine::targets::object_matches(s, filter, id, Asker::new(src.controller, Some(src.id))))
        })
    })
}

/// Rules 120.6 / 702.19b: how much more damage is lethal to the creature
/// `id` with `marked` damage already on it: its toughness less that, or,
/// judged by power (`lethal_damage_by_power`), its power less that, at
/// least 1 damage in all (a creature with 0 power isn't destroyed without
/// damage); never below 0.
pub(crate) fn lethal_damage_left(s: &GameState, id: ObjectId, marked: i32) -> i32 {
    if lethal_damage_by_power(s, id) {
        (s.power(id).unwrap_or(0).max(1) - marked).max(0)
    } else {
        (s.toughness(id).unwrap_or(0) - marked).max(0)
    }
}
