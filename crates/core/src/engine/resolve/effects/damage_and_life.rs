//! Damage, fights, and life gained, lost, set and exchanged.

use super::super::Progress;
use super::super::context::{amount, matching, object_ids, objects_as_known, players};
use super::{
    add_continuous, continuous_on, deal_measuring_excess, excess_threshold, fight,
    names_event_object,
};
use crate::ability::{Ability, StaticAbility};
use crate::action::GameAction;
use crate::effect::{
    Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef, ShieldAction, That,
};
use crate::engine::ask::{Shown, ask};
use crate::engine::damage::{DamageTarget, gain_life, lose_life};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{
    ContinuousEffectKind, Decision, Duration, EffectChoice, GameState, ResolutionContext,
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
        // Rule 608.2d: the controller divides the counters among any number
        // of the untargeted objects, each chosen one getting at least one.
        // Rule 608.2d: the damage is divided among untargeted objects as it
        // resolves, each chosen one dealt at least 1.
        Effect::DivideDamage {
            from,
            among,
            amount: a,
        } => {
            let Some(source) = object_ids(s, ctx, from).first().copied() else {
                return Progress::Continue;
            };
            let n = amount(s, ctx, a).max(0) as u32;
            let candidates: Vec<ObjectId> = object_ids(s, ctx, among)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
                .collect();
            match candidates.as_slice() {
                _ if n == 0 => {}
                [] => {}
                // Only one way to divide it.
                [only] => {
                    let first_event = s.history.this_turn.len();
                    let to = DamageTarget::Object(*only);
                    crate::engine::damage::deal_simultaneously(
                        s,
                        vec![(source, to, n as i32, false)],
                    );
                    crate::engine::damage::dealt_at_once(s, first_event);
                }
                _ => {
                    return Progress::Pause {
                        player: ctx.chooser.unwrap_or(ctx.controller),
                        choice: EffectChoice::DivideDamage {
                            source,
                            candidates,
                            amount: n,
                            wanted: ctx.wanted_among(s, among),
                        },
                    };
                }
            }
        }
        // Rules 608.2d / 120.1: the controller chooses the player or one of
        // their planeswalkers.
        Effect::DealDamageToPlayerOrPlaneswalker {
            from,
            player,
            amount: a,
        } => {
            let Some(player) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            let planeswalkers: Vec<ObjectId> = s
                .battlefield
                .iter()
                .copied()
                .filter(|id| {
                    s.object(*id).is_some_and(|o| o.controller == player)
                        && s.characteristics_arc(*id)
                            .is_some_and(|c| c.has_type(crate::card::CardType::Planeswalker))
                })
                .collect();
            if planeswalkers.is_empty() {
                queue.push_front(Effect::DealDamage {
                    from: from.clone(),
                    to: DamageTo::Players(PlayerRef::Specific(player)),
                    amount: a.clone(),
                });
            } else {
                return Progress::Pause {
                    player: ctx.chooser.unwrap_or(ctx.controller),
                    choice: EffectChoice::DamageRecipient {
                        player,
                        planeswalkers,
                        from: from.clone(),
                        amount: a.clone(),
                    },
                };
            }
        }
        Effect::DealDamage {
            from,
            to,
            amount: a,
        } => {
            deal_damage_at_once(s, ctx, &[(from, vec![(to.clone(), a.clone())])]);
        }
        Effect::DealDamageAtOnce { from, parts, also } => {
            let groups: Vec<(&Objects, Vec<(DamageTo, Amount)>)> =
                std::iter::once((from, parts.clone()))
                    .chain(
                        also.iter()
                            .map(|(f, to, a)| (f, vec![(to.clone(), a.clone())])),
                    )
                    .collect();
            deal_damage_at_once(s, ctx, &groups);
        }
        Effect::DealDamageWithExcessTo {
            from,
            to,
            amount: a,
            excess_to,
        } => {
            let Some(source) = damage_sources(s, ctx, from).first().copied() else {
                return Progress::Continue;
            };
            let first_event = s.history.this_turn.len();
            let n = amount(s, ctx, a).max(0);
            // Rules 120.4a / 120.10: the damage beyond lethal is the
            // excess, dealt to the other recipient instead, at the same
            // time (one damage event).
            ctx.last_excess = 0;
            let mut dealt = vec![];
            for id in object_ids(s, ctx, to) {
                let lethal = excess_threshold(s, source, id).map_or(n, |t| n.min(t.max(0)));
                dealt.push((DamageTarget::Object(id), lethal));
                if n > lethal
                    && let Some(p) = players(s, ctx, *excess_to).first().copied()
                {
                    dealt.push((DamageTarget::Player(p), n - lethal));
                    ctx.last_excess += n - lethal;
                }
            }
            crate::engine::damage::deal_simultaneously(
                s,
                dealt
                    .into_iter()
                    .map(|(target, n)| (source, target, n, false))
                    .collect(),
            );
            crate::engine::damage::dealt_at_once(s, first_event);
            ctx.last_damaged = damaged_since(s, first_event);
            ctx.last_count = Some(damage_dealt_since(s, first_event, &[source]));
        }
        Effect::Fight { a, b } => {
            let first_event = s.history.this_turn.len();
            if let (Some(a), Some(b)) = (
                object_ids(s, ctx, a).first().copied(),
                object_ids(s, ctx, b).first().copied(),
            ) {
                // Rule 120.4b: the excess damage the second one was dealt.
                ctx.last_excess = fight(s, &[(a, b)]);
            } else {
                ctx.last_excess = 0;
            }
            crate::engine::damage::dealt_at_once(s, first_event);
            ctx.last_damaged = damaged_since(s, first_event);
        }
        Effect::FightDifferentOnes { fighters, others } => {
            let fighters = object_ids(s, ctx, fighters);
            let others = object_ids(s, ctx, others);
            let Some(pairs) = pair_off(s, ctx.controller, fighters, others) else {
                return Progress::Continue;
            };
            let first_event = s.history.this_turn.len();
            ctx.last_excess = fight(s, &pairs);
            crate::engine::damage::dealt_at_once(s, first_event);
            ctx.last_damaged = damaged_since(s, first_event);
        }
        Effect::GainLife { player, amount: a } => {
            let n = amount(s, ctx, a);
            let mut total = 0;
            for p in players(s, ctx, *player) {
                total += gain_life(s, p, n, Some(ctx.source), Some(ctx.controller));
            }
            ctx.last_count = Some(total);
        }
        // Rules 119.3 / 119.9: one life gain per player, a player listed
        // twice gaining twice as much at once.
        Effect::GainLifeEach {
            players: who,
            amount: a,
        } => {
            let n = amount(s, ctx, a);
            let mut gains: Vec<(PlayerId, i32)> = vec![];
            for p in who.iter().flat_map(|w| players(s, ctx, *w)) {
                match gains.iter_mut().find(|(q, _)| *q == p) {
                    Some(g) => g.1 += n,
                    None => gains.push((p, n)),
                }
            }
            let mut total = 0;
            for (p, n) in gains {
                total += gain_life(s, p, n, Some(ctx.source), Some(ctx.controller));
            }
            ctx.last_count = Some(total);
        }
        Effect::LoseLife { player, amount: a } => {
            // Rule 608.2c: told to each of several players, each one's
            // number is their own ("each player loses half their life"),
            // all computed before anyone loses any.
            let each: Vec<(PlayerId, i32)> = players(s, ctx, *player)
                .into_iter()
                .map(|p| {
                    if player.is_each() {
                        let mut bound = ctx.clone();
                        bound.that_player = Some(p);
                        (p, amount(s, &bound, a))
                    } else {
                        (p, amount(s, ctx, a))
                    }
                })
                .collect();
            let mut total = 0;
            for (p, n) in each {
                total += lose_life(s, p, n, ctx.controller);
            }
            ctx.last_count = Some(total);
        }
        Effect::RemoveMarkedDamage(what) => {
            for id in object_ids(s, ctx, what) {
                // Rule 120.6: the damage marked on it is removed (and with
                // it the deathtouch damage it included, 702.2b).
                if let Some(obj) = s.object_mut(id).filter(|o| o.is_on_battlefield())
                    && obj.damage > 0
                {
                    obj.damage = 0;
                    obj.damage_by_source.clear();
                    obj.deathtouch_damage = false;
                    s.log(msg!("log-damage-removed", card = s.name_arg(id)));
                }
            }
        }
        Effect::DamageShield(spec) => create_damage_shields(s, ctx, spec),
        // Rule 106.4: the player loses all their unspent mana.
        // Rule 615.12: for this resolution's damage only.
        Effect::DamageCantBePrevented => {
            let rule = StaticAbility::damage_from_cant_be_prevented(ObjectFilter::them());
            crate::engine::zones::rule_about(
                s,
                ctx.controller,
                rule,
                ctx.source,
                Duration::UntilResolved,
            );
        }
        Effect::ExchangeLifeTotals { a, b } => {
            // Rules 701.12a / 701.12c: each gains or loses the difference;
            // a player who can't gain (or lose) life can't be given a
            // higher (or lower) total, and then nothing is exchanged.
            let (Some(pa), Some(pb)) = (
                players(s, ctx, *a).first().copied(),
                players(s, ctx, *b).first().copied(),
            ) else {
                return Progress::Continue;
            };
            let (la, lb) = (s.player(pa).life, s.player(pb).life);
            let can = |p: PlayerId, from: i32, to: i32| {
                if to > from {
                    !s.cant_gain_life(p)
                } else if to < from {
                    !s.cant_lose_life(p)
                } else {
                    true
                }
            };
            if pa != pb && can(pa, la, lb) && can(pb, lb, la) {
                for (p, from, to) in [(pa, la, lb), (pb, lb, la)] {
                    if to > from {
                        gain_life(s, p, to - from, Some(ctx.source), Some(ctx.controller));
                    } else {
                        lose_life(s, p, from - to, ctx.controller);
                    }
                }
            }
        }
        Effect::ExchangeLifeWithPowerToughness {
            player,
            what,
            toughness,
        } => {
            let (Some(p), Some(id)) = (
                players(s, ctx, *player).first().copied(),
                object_ids(s, ctx, what).first().copied(),
            ) else {
                return Progress::Continue;
            };
            let value = if *toughness {
                s.toughness(id)
            } else {
                s.power(id)
            };
            let Some(value) = value else {
                return Progress::Continue;
            };
            let life = s.player(p).life;
            let allowed = if value > life {
                !s.cant_gain_life(p)
            } else if value < life {
                !s.cant_lose_life(p)
            } else {
                true
            };
            if !allowed {
                return Progress::Continue;
            }
            if value > life {
                gain_life(s, p, value - life, Some(ctx.source), Some(ctx.controller));
            } else if value < life {
                lose_life(s, p, life - value, ctx.controller);
            }
            let changes = if *toughness {
                crate::effect::CharacteristicChanges {
                    set_base_toughness: Some(life),
                    ..Default::default()
                }
            } else {
                crate::effect::CharacteristicChanges {
                    set_base_power: Some(life),
                    ..Default::default()
                }
            };
            s.log(msg!(
                "log-exchanges-life",
                player = s.player_arg(p),
                life = life,
                card = s.name_arg(id),
                value = value
            ));
            continuous_on(
                s,
                ctx,
                what,
                ContinuousEffectKind::Characteristics(changes),
                false,
            );
        }
        // Rules 701.19a / 614.8.
        Effect::RegenerateThen { what, then } => {
            let affected = object_ids(s, ctx, what);
            add_continuous(
                s,
                ContinuousEffectKind::RegenerationShieldThen(crate::state::RegenerationThen {
                    controller: ctx.controller,
                    source: ctx.source,
                    targets: ctx.targets[..ctx.targets.len() - ctx.ride_along].to_vec(),
                    then: then.clone(),
                }),
                affected,
            );
        }
        Effect::SetLifeTotal { player, amount: a } => {
            // Rule 119.5: the player gains or loses the difference, so
            // life-gain and life-loss replacements and triggers apply.
            let n = amount(s, ctx, a);
            for p in players(s, ctx, *player) {
                let life = s.player(p).life;
                s.log(msg!(
                    "log-life-total-becomes",
                    player = s.player_arg(p),
                    life = n
                ));
                if n > life {
                    gain_life(s, p, n - life, Some(ctx.source), Some(ctx.controller));
                } else if n < life {
                    lose_life(s, p, life - n, ctx.controller);
                }
            }
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rules 120.1 / 120.4a / 608.2h: each group's source deals each of its
/// parts' damage to its recipients in one instruction (several sources
/// each dealing theirs, and other sources' damage in the same instruction,
/// `DealDamageAtOnce::also`), all at the same time; every amount is
/// determined before any is dealt (`Effect::DealDamage`,
/// `Effect::DealDamageAtOnce`).
fn deal_damage_at_once(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    groups: &[(&Objects, Vec<(DamageTo, Amount)>)],
) {
    let mut sources = vec![];
    let mut dealt = vec![];
    for (from, parts) in groups {
        let mine = damage_sources(s, ctx, from);
        group_damage(s, ctx, &mine, parts, &mut dealt);
        sources.extend(mine);
    }
    if sources.is_empty() {
        return;
    }
    let first_event = s.history.this_turn.len();
    // Rules 120.4a / 120.10: excess damage is what the damage actually
    // dealt goes beyond lethal damage to a creature or beyond a
    // planeswalker's loyalty: that of the last part.
    ctx.last_excess = deal_measuring_excess(s, dealt);
    crate::engine::damage::dealt_at_once(s, first_event);
    ctx.last_damaged = damaged_since(s, first_event);
    // Rules 120.3 / 608.2h: "the damage dealt this way" is the damage these
    // sources actually dealt (none that was prevented, 615.6), wherever a
    // redirection sent it (614.9).
    ctx.last_count = Some(damage_dealt_since(s, first_event, &sources));
}

/// The damage `sources` each deal to each part's recipients (rule 120.1),
/// every amount determined now (608.2h), added to `dealt` as (source,
/// recipient, amount).
fn group_damage(
    s: &GameState,
    ctx: &mut ResolutionContext,
    sources: &[ObjectId],
    parts: &[(DamageTo, Amount)],
    dealt: &mut Vec<(ObjectId, DamageTarget, i32)>,
) {
    let recipients: Vec<_> = parts
        .iter()
        .map(|(to, a)| (damage_recipients(s, ctx, to), a))
        .collect();
    let it = ctx.affected;
    let that_player = ctx.that_player;
    for &source in sources {
        ctx.damage_source = Some(source);
        for ((targets_, a), (to, _)) in recipients.iter().zip(parts) {
            // Rule 120.1: "deals damage to itself" / "to its controller"
            // (120.3, 608.2h: the controller as the source is or last
            // existed).
            let own;
            let targets_: &[(DamageTarget, i32)] = match to {
                DamageTo::Itself => {
                    own = vec![(DamageTarget::Object(source), 1)];
                    &own
                }
                DamageTo::ItsController => {
                    own = s
                        .last_known_object(source)
                        .map(|o| (DamageTarget::Player(o.controller), 1))
                        .into_iter()
                        .collect();
                    &own
                }
                DamageTo::WhatItsAttachedTo => {
                    own = s
                        .last_known_object(source)
                        .and_then(|o| o.attached_to)
                        .map(|host| (DamageTarget::Object(host), 1))
                        .into_iter()
                        .collect();
                    &own
                }
                _ => targets_,
            };
            for &(target, listings) in targets_ {
                ctx.listings = listings;
                // "To each creature for each Aura attached to that
                // creature": each amount is about its own recipient, unless
                // "it" is already something else (`ForEachObject`).
                if let (None, DamageTarget::Object(id)) = (it, target) {
                    ctx.affected = Some(id);
                }
                // "To each player who ..., equal to the number they chose":
                // likewise, each amount is about its own player.
                if let (None, DamageTo::Players(_), DamageTarget::Player(p)) =
                    (that_player, to, target)
                {
                    ctx.that_player = Some(p);
                }
                dealt.push((source, target, amount(s, ctx, a)));
                ctx.affected = it;
                ctx.that_player = that_player;
            }
        }
    }
    ctx.damage_source = None;
    ctx.listings = 1;
}

/// Rule 120.3: the permanents dealt damage since this turn's event number
/// `first` (by the damage instruction being followed: nothing else happens
/// while it is), in the order they were dealt it. Damage that was
/// prevented was never dealt (615.6), so it isn't among them.
fn damaged_since(s: &GameState, first: usize) -> Vec<ObjectId> {
    let mut damaged = vec![];
    for e in s.history.this_turn.since(first).iter() {
        if let crate::event::GameEvent::DamageDealt {
            object: Some(id), ..
        } = e
            && !damaged.contains(id)
        {
            damaged.push(*id);
        }
    }
    damaged
}

/// The damage `sources` dealt since this turn's event `first`.
fn damage_dealt_since(s: &GameState, first: usize, sources: &[ObjectId]) -> i32 {
    s.history
        .this_turn
        .since(first)
        .iter()
        .map(|e| match e {
            crate::event::GameEvent::DamageDealt { source, amount, .. }
                if sources.contains(source) =>
            {
                *amount
            }
            _ => 0,
        })
        .sum()
}

/// Rules 701.14a / 608.2d: "each of [fighters] fights a different one of
/// [others]": `player` pairs them off, choosing for each of those there are
/// fewer of (the others, when there are as many) which of the rest it
/// fights; the ones left over don't fight. `None` while a choice is still
/// to be made.
fn pair_off(
    s: &mut GameState,
    player: PlayerId,
    fighters: Vec<ObjectId>,
    others: Vec<ObjectId>,
) -> Option<Vec<(ObjectId, ObjectId)>> {
    let others_choose = others.len() <= fighters.len();
    let (each, mut candidates) = if others_choose {
        (others, fighters)
    } else {
        (fighters, others)
    };
    let mut pairs = vec![];
    for with in each {
        let chosen = match candidates[..] {
            [only] => only,
            _ => {
                let question = Decision::EffectChoice {
                    player,
                    choice: EffectChoice::Fight {
                        with,
                        candidates: candidates.clone(),
                    },
                };
                ask(s, question, Shown::Now, |_, answer| match answer {
                    GameAction::ChooseObjects { objects, .. } if matches!(objects[..], [one] if candidates.contains(&one)) => {
                        Ok(objects[0])
                    }
                    _ => Err(InvalidAction::InvalidChoice {
                        reason: msg!("errors-choose-exactly-one-candidate"),
                    }),
                })?
            }
        };
        candidates.retain(|c| *c != chosen);
        pairs.push(if others_choose {
            (chosen, with)
        } else {
            (with, chosen)
        });
    }
    Some(pairs)
}

/// The objects that deal the damage of an `Effect::DealDamage`. Rules 113.7a /
/// 603.10a / 608.2h: an ability exists apart from its source, so a permanent
/// that has left the battlefield ("when this creature dies, it deals 2
/// damage", a token that has ceased to exist included) still deals the damage,
/// as it last existed there, not as the card it became (400.7); likewise the
/// permanent a triggering event was about ("whenever a creature is turned face
/// up, it deals damage"). Its id on the battlefield is kept, so the damage
/// reads its last known information (`engine::damage`).
fn damage_sources(s: &GameState, ctx: &ResolutionContext, from: &Objects) -> Vec<ObjectId> {
    // The permanent `id` was, if it was one and is no longer on the
    // battlefield under that id.
    let left_battlefield = |id: ObjectId| {
        s.last_known
            .get(&id)
            .map(|o| o.id)
            .filter(|&was| !s.object(was).is_some_and(|o| o.is_on_battlefield()))
    };
    match from {
        Objects::This if !ctx.spell => match s.last_known.get(&ctx.source) {
            // An ability of the permanent itself, activated or triggered
            // while it was on the battlefield (the snapshot is under its
            // own id).
            Some(lk) if lk.id == ctx.source => match left_battlefield(ctx.source) {
                Some(was) => vec![was],
                None => object_ids(s, ctx, from),
            },
            // A leaves-the-battlefield trigger looking back (603.10a): its
            // source is the card the permanent became, or nothing once a
            // token has ceased to exist (111.7). An ability that works from
            // the graveyard is the card's there, not the permanent's.
            Some(lk) => {
                let looks_back = s.object(ctx.source).is_none()
                    || ctx
                        .ability_index
                        .and_then(|i| lk.card.abilities.get(i))
                        .is_some_and(|a| matches!(a, Ability::Triggered(t) if t.functions_in.covers(crate::ability::FunctionsIn::Battlefield)));
                match left_battlefield(ctx.source) {
                    Some(was) if looks_back => vec![was],
                    _ => object_ids(s, ctx, from),
                }
            }
            None => object_ids(s, ctx, from),
        },
        what if names_event_object(ctx, what) => object_ids(s, ctx, from)
            .into_iter()
            .map(|id| left_battlefield(id).unwrap_or(id))
            .collect(),
        _ => object_ids(s, ctx, from),
    }
}

/// Rule 120.1: the players and permanents a damage instruction deals damage
/// to, each with how many times it was listed as a target (divided
/// damage, 601.2d). Rule 120.4d: `DamageTo::Several` lists them all for one
/// instruction; one listed twice is dealt damage once.
fn damage_recipients(
    s: &GameState,
    ctx: &ResolutionContext,
    to: &DamageTo,
) -> Vec<(DamageTarget, i32)> {
    let mut targets_: Vec<(DamageTarget, i32)> = vec![];
    match to {
        DamageTo::Target(_) | DamageTo::That(_) => match match to {
            DamageTo::Target(i) => ctx.target(*i),
            DamageTo::That(That::Triggering) => ctx.roles.object,
            DamageTo::That(that @ That::Called(_)) => ctx.that(*that).map(Target::Object),
            _ => ctx.roles.other,
        } {
            Some(Target::Object(id)) => targets_.push((DamageTarget::Object(id), 1)),
            Some(Target::Player(p)) => targets_.push((DamageTarget::Player(p), 1)),
            Some(Target::Unchosen) | None => {}
        },
        DamageTo::EachTarget | DamageTo::EachTargetFrom(_) => {
            let from = match to {
                DamageTo::EachTargetFrom(n) => *n,
                _ => 0,
            };
            for t in ctx.chosen_targets().iter().skip(from).flatten() {
                let target = match t {
                    Target::Object(id) => DamageTarget::Object(*id),
                    Target::Player(p) => DamageTarget::Player(*p),
                    Target::Unchosen => continue,
                };
                match targets_.iter_mut().find(|(x, _)| *x == target) {
                    Some(entry) => entry.1 += 1,
                    None => targets_.push((target, 1)),
                }
            }
        }
        DamageTo::Players(who) => {
            for p in players(s, ctx, *who) {
                targets_.push((DamageTarget::Player(p), 1));
            }
        }
        // Rule 508.1b: what the creature is attacking, as it is now
        // or was when it last was attacking: a player or planeswalker
        // only, never a battle.
        DamageTo::WhatItAttacks(creature) => {
            let attacking = objects_as_known(s, ctx, creature)
                .first()
                .and_then(|id| s.last_known_object(*id))
                .and_then(|o| o.attacking);
            match attacking {
                Some(crate::object::AttackTarget::Player(p)) => {
                    targets_.push((DamageTarget::Player(p), 1))
                }
                Some(crate::object::AttackTarget::Planeswalker(pw)) => {
                    targets_.push((DamageTarget::Object(pw), 1))
                }
                Some(
                    crate::object::AttackTarget::Battle(_)
                    | crate::object::AttackTarget::Nothing { .. },
                )
                | None => {}
            }
        }
        DamageTo::Each(filter) => {
            for id in matching(s, ctx, filter) {
                targets_.push((DamageTarget::Object(id), 1));
            }
        }
        // Relative to each source: `DealDamage` handles it.
        DamageTo::Itself | DamageTo::ItsController | DamageTo::WhatItsAttachedTo => {}
        DamageTo::Several(all) => {
            for to in all {
                for (target, listings) in damage_recipients(s, ctx, to) {
                    if !targets_.iter().any(|(x, _)| *x == target) {
                        targets_.push((target, listings));
                    }
                }
            }
        }
    }
    targets_
}

/// Rules 615.7-615.9 / 614.9: creates the prevention or redirection
/// shields a `DamageShield` describes, until end of turn.
fn create_damage_shields(s: &mut GameState, ctx: &mut ResolutionContext, spec: &DamageShield) {
    // Rule 609.7: "a source of your choice" was chosen by an earlier
    // instruction; no source chosen, no shield.
    let source = match &spec.source {
        Some(what) => match object_ids(s, ctx, what).first().copied() {
            Some(id) => Some(id),
            None => return,
        },
        None => None,
    };
    // Rule 615.9: the properties rechecked are the ones stated now ("of
    // the chosen color": the color chosen as this resolves).
    let recheck = spec.recheck.as_ref().map(|f| ctx.capture(s, f));
    // Rule 614.9: the recipient of redirected damage is determined now.
    let redirect_to = match &spec.action {
        // The source's controller, as the damage would be dealt.
        ShieldAction::RedirectTo(DamageTo::ItsController) => None,
        ShieldAction::RedirectTo(to) => match damage_recipients(s, ctx, to).first() {
            Some((t, _)) => Some(t.as_target()),
            None => return,
        },
        _ => None,
    };
    // Rule 611.2c: a shield on the damage that would be dealt to
    // [permanents] changes no characteristics, so it isn't fixed to the
    // ones there now: they're judged as the damage would be dealt. Rule
    // 615.11: but "the next N damage that would be dealt to each of [them]"
    // is a shield for each one there as it resolves.
    let each_its_own =
        matches!(spec.to, DamageTo::Each(_)) && (spec.amount.is_some() || spec.next_only);
    let (to, matching_filters) = if !each_its_own {
        judged_as_dealt(s, ctx, &spec.to)
    } else {
        (spec.to.clone(), vec![])
    };
    let recipients = damage_recipients(s, ctx, &to);
    // Rule 615.11: one shield each, unless one shield covers them all.
    let groups: Vec<Vec<(DamageTarget, i32)>> = match to {
        DamageTo::Several(_) => vec![recipients],
        _ => recipients.into_iter().map(|r| vec![r]).collect(),
    };
    // Rules 615.8 / 120.3: a shield on whatever the source would deal
    // damage to has no recipients to list.
    let groups = if spec.any_recipient {
        vec![vec![]]
    } else {
        groups
    };
    for group in groups {
        let listings = match group.first() {
            Some(&(_, listings)) => listings,
            None if spec.any_recipient || !matching_filters.is_empty() => 1,
            None => continue,
        };
        ctx.listings = listings;
        let amount = spec
            .amount
            .as_ref()
            .map(|a| amount(s, ctx, a).max(0) as u32);
        ctx.listings = 1;
        if amount == Some(0) {
            continue;
        }
        let mut players = vec![];
        let mut objects = vec![];
        for (t, _) in group {
            match t {
                DamageTarget::Player(p) => players.push(p),
                DamageTarget::Object(id) => objects.push(id),
            }
        }
        let shield = crate::state::PreventionShield {
            players,
            objects: objects.clone(),
            source,
            recheck: recheck.clone(),
            controller: ctx.controller,
            origin: Some(ctx.source),
            targets: ctx.chosen_targets().to_vec(),
            combat: spec.combat,
            next_only: spec.next_only,
            amount,
            action: spec.action.clone(),
            redirect_to,
            then: spec.then.clone(),
            any_recipient: spec.any_recipient,
            matching: matching_filters.clone(),
        };
        let timestamp = s.next_timestamp;
        s.next_timestamp += 1;
        // Rule 400.7: the shield is about these objects; it's forgotten
        // once none of them exists any more.
        let origin = Some(s.origin_in(ctx));
        s.continuous_effects.push(crate::state::ContinuousEffect {
            origin,
            kind: ContinuousEffectKind::PreventionShield(shield),
            affected: source.into_iter().chain(objects).collect(),
            duration: Duration::UntilEndOfTurn,
            timestamp,
            key: None,
        });
    }
}

/// Rule 611.2c: `to` without its `Each(filter)` parts, and those filters
/// (resolved now: "you", the chosen values), for a shield that judges them
/// as the damage would be dealt.
fn judged_as_dealt(
    s: &GameState,
    ctx: &ResolutionContext,
    to: &DamageTo,
) -> (DamageTo, Vec<crate::target::ObjectFilter>) {
    let resolve = |f: &crate::target::ObjectFilter| ctx.capture(s, f);
    match to {
        DamageTo::Each(filter) => (DamageTo::Several(vec![]), vec![resolve(filter)]),
        DamageTo::Several(all) if all.iter().any(|t| matches!(t, DamageTo::Each(_))) => {
            let mut rest = vec![];
            let mut filters = vec![];
            for t in all {
                match t {
                    DamageTo::Each(filter) => filters.push(resolve(filter)),
                    other => rest.push(other.clone()),
                }
            }
            (DamageTo::Several(rest), filters)
        }
        other => (other.clone(), vec![]),
    }
}
