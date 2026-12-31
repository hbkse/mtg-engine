//! Who controls what: layer 2 of the layer system (rule 613.1b).
//!
//! A permanent or spell is controlled by whoever the last applied
//! control-changing effect says, else by its default controller (110.2:
//! the player under whose control it entered; 112.2 / 110.2b: the player
//! who put the spell on the stack), kept in `GameObject::base_controller`
//! while any effect applies. The effects are:
//! - those of resolved spells and abilities (611.2), each a
//!   `ContinuousEffectKind::ControlChange` with its own duration (611.2a:
//!   until the end of the game if none is stated) and timestamp (613.7b),
//!   giving control to a player fixed as it began, over objects fixed then
//!   too (611.2c). Gaining control of what one already controls is such an
//!   effect too: it matters once another one ends;
//! - "you control enchanted permanent" (`StaticAbility::
//!   GainControlOfAttached`), for as long as it's attached (611.3a), with
//!   the timestamp of the Aura (613.7a, 613.7e), giving control to whoever
//!   controls the Aura. Layer 2 comes before the layers that remove
//!   abilities (613.6), so its copiable values say whether it has it.
//!
//! - "the monarch controls enchanted permanent" (`StaticAbility::
//!   MonarchControlsAttached`): the same, giving control to the monarch
//!   (726.1), if there is one.
//!
//! They apply in timestamp order (613.7), except that an Aura's effect
//! waits for one that changes who controls that Aura: it changes what the
//! Aura's does (613.8a-b).
//!
//! `GameObject::controller` holds the answer, which everything reads.
//! `settle` brings it up to date, and is called wherever an effect begins
//! or ends: nothing else changes the controller of a permanent or spell.

use crate::ability::{Ability, StaticAbility};
use crate::engine::asker::Asker;
use crate::engine::{combat, triggers, zones};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::stack::StackSource;
use crate::state::{ContinuousEffect, ContinuousEffectKind, Duration, GameState};
use crate::zone::Zone;
use std::collections::BTreeMap;

/// Who a control-changing effect gives control to.
#[derive(Copy, Clone)]
enum To {
    Player(PlayerId),
    /// The controller of the Aura whose static ability it is.
    ControllerOf(ObjectId),
    /// The monarch, if there is one (rule 726.1).
    Monarch,
}

struct ControlEffect {
    timestamp: u64,
    to: To,
    affected: Vec<ObjectId>,
}

type Controllers = BTreeMap<ObjectId, PlayerId>;

/// Rules 110.2 / 112.2 / 702.26e: only permanents (phased in) and spells
/// have a controller an effect can change.
fn can_be_controlled(o: &GameObject) -> bool {
    matches!(o.zone, Zone::Battlefield | Zone::Stack)
}

/// The object `aura` gives control of, and to whom ("you control" or "the
/// monarch controls enchanted permanent"), if it does.
fn taken_by(s: &GameState, aura: &GameObject) -> Option<(ObjectId, To)> {
    let host = aura.attached_to?;
    if s.object(host).is_none_or(|h| !h.is_on_battlefield()) {
        return None;
    }
    let to = aura
        .values_after_layer_1()
        .abilities
        .iter()
        .find_map(|a| match a {
            Ability::Static(StaticAbility::GainControlOfAttached) => {
                Some(To::ControllerOf(aura.id))
            }
            Ability::Static(StaticAbility::MonarchControlsAttached) => Some(To::Monarch),
            _ => None,
        })?;
    Some((host, to))
}

/// The control-changing effects that apply now, in timestamp order.
fn effects(s: &GameState) -> Vec<ControlEffect> {
    let mut out: Vec<ControlEffect> = s
        .continuous_effects
        .iter()
        .filter_map(|e| match e.kind {
            ContinuousEffectKind::ControlChange { player } if e.duration.in_effect(s) => {
                Some(ControlEffect {
                    timestamp: e.timestamp,
                    to: To::Player(player),
                    affected: e.affected.clone(),
                })
            }
            _ => None,
        })
        .chain(s.permanents().filter_map(|aura| {
            let (host, to) = taken_by(s, aura)?;
            Some(ControlEffect {
                timestamp: aura.timestamp,
                to,
                affected: vec![host],
            })
        }))
        .collect();
    out.sort_by_key(|e| e.timestamp);
    out
}

/// Rule 613.8a: whether applying `other` now would change what `e` does:
/// it would change who controls the Aura `e` is from.
fn depends_on(s: &GameState, e: &ControlEffect, other: &ControlEffect, now: &Controllers) -> bool {
    let To::ControllerOf(aura) = e.to else {
        return false;
    };
    other.affected.contains(&aura) && given_to(s, other, now) != now.get(&aura).copied()
}

fn given_to(s: &GameState, e: &ControlEffect, now: &Controllers) -> Option<PlayerId> {
    match e.to {
        To::Player(p) => Some(p),
        To::ControllerOf(aura) => now.get(&aura).copied(),
        To::Monarch => s.monarch,
    }
}

/// Rules 613.8b-c: which of the effects still to apply applies next: the
/// earliest that depends on no other, or only on ones it's in a dependency
/// loop with.
fn next_to_apply(s: &GameState, waiting: &[ControlEffect], now: &Controllers) -> usize {
    let on = |i: usize| {
        (0..waiting.len()).filter(move |j| *j != i && depends_on(s, &waiting[i], &waiting[*j], now))
    };
    let reaches = |from: usize, to: usize| {
        let mut seen = vec![from];
        let mut frontier = vec![from];
        while let Some(i) = frontier.pop() {
            for j in on(i) {
                if j == to {
                    return true;
                }
                if !seen.contains(&j) {
                    seen.push(j);
                    frontier.push(j);
                }
            }
        }
        false
    };
    (0..waiting.len())
        .find(|i| on(*i).all(|j| reaches(j, *i)))
        // Every dependency chain ends in a free effect or a loop.
        .unwrap_or(0)
}

/// The controller each permanent and spell has with every control-changing
/// effect applied (rule 613.1b).
fn controllers(s: &GameState) -> Controllers {
    let mut now: Controllers = s
        .objects
        .values()
        .filter(|o| can_be_controlled(o))
        .map(|o| (o.id, o.base_controller.unwrap_or(o.controller)))
        .collect();
    let mut waiting = effects(s);
    while !waiting.is_empty() {
        let e = waiting.remove(next_to_apply(s, &waiting, &now));
        let Some(to) = given_to(s, &e, &now) else {
            continue;
        };
        for id in &e.affected {
            if let Some(c) = now.get_mut(id) {
                *c = match (e.to, s.object(*id)) {
                    // Rule 101.2: an Aura whose controller has just changed
                    // can't give a player what they can't gain control of.
                    (To::ControllerOf(_) | To::Monarch, Some(o)) if cant_gain(s, *id, to) => {
                        o.controller
                    }
                    _ => to,
                };
            }
        }
    }
    now
}

/// Rule 101.2: whether an effect says `player` can't gain control of `id`,
/// which another player controls (`StaticAbility::CantGainControl`).
fn cant_gain(s: &GameState, id: ObjectId, player: PlayerId) -> bool {
    if s.object(id).is_none_or(|o| o.controller == player) {
        return false;
    }
    let _layers = s.layer_session();
    s.static_sources().any(|o| {
        s.active_statics(o).iter().any(|st| {
            matches!(st, StaticAbility::CantGainControl { what, who }
            if GameState::who_ok(*who, player, o.controller)
                && crate::engine::targets::object_matches(
                    s,
                    what,
                    id,
                    Asker::new(o.controller, Some(o.id)),
                ))
        })
    })
}

/// Rule 611.2: a resolving spell or ability gives `player` control of these
/// permanents and spells for `duration`. The caller settles control once
/// everything it does at once has begun.
fn begin(s: &mut GameState, what: &[ObjectId], player: PlayerId, duration: Duration) {
    let affected: Vec<ObjectId> = what
        .iter()
        .copied()
        .filter(|id| s.object(*id).is_some_and(can_be_controlled))
        .filter(|id| !cant_gain(s, *id, player))
        .collect();
    if affected.is_empty() {
        return;
    }
    for id in &affected {
        if let Some(o) = s.object_mut(*id) {
            o.base_controller.get_or_insert(o.controller);
        }
    }
    let timestamp = s.next_timestamp;
    s.next_timestamp += 1;
    let origin = s.resolving_origin();
    s.continuous_effects.push(ContinuousEffect {
        origin,
        kind: ContinuousEffectKind::ControlChange { player },
        affected,
        duration,
        timestamp,
        key: None,
    });
}

/// "`player` gains control of [these]" for `duration` (rules 611.2, 613.1b).
pub(crate) fn gain(s: &mut GameState, what: &[ObjectId], player: PlayerId, duration: Duration) {
    begin(s, what, player, duration);
    settle(s);
}

/// Rule 701.12b: the controllers of `a` and of `b` simultaneously gain
/// control of each other's objects.
pub(crate) fn exchange(s: &mut GameState, a: &[ObjectId], b: &[ObjectId]) {
    let controller = |of: &[ObjectId]| {
        of.first()
            .and_then(|id| s.object(*id))
            .map(|o| o.controller)
    };
    let (Some(ca), Some(cb)) = (controller(a), controller(b)) else {
        return;
    };
    // Rule 701.12a: if the whole exchange can't happen, none of it does.
    if a.iter().any(|id| cant_gain(s, *id, cb)) || b.iter().any(|id| cant_gain(s, *id, ca)) {
        return;
    }
    begin(s, a, cb, Duration::Permanent);
    begin(s, b, ca, Duration::Permanent);
    settle(s);
}

/// The objects whose controller isn't who the effects say, with who
/// controls them and who should.
fn changes(s: &GameState) -> Vec<(ObjectId, PlayerId, PlayerId)> {
    controllers(s)
        .into_iter()
        .filter_map(|(id, to)| {
            let from = s.object(id)?.controller;
            (from != to).then_some((id, from, to))
        })
        .collect()
}

/// `settle` for a position being set up (`Scenario`): the controllers it
/// starts with, which nothing changed.
pub(crate) fn set_up(s: &mut GameState) {
    for (id, from, to) in changes(s) {
        if let Some(o) = s.object_mut(id) {
            o.base_controller.get_or_insert(from);
            o.controller = to;
        }
    }
}

/// Brings every controller up to date with the control-changing effects
/// that apply now, all at once, then does what follows from the changes.
pub(crate) fn settle(s: &mut GameState) {
    // A change can end another effect ("for as long as you control ...",
    // 611.2b), changing more.
    loop {
        let concerned = s
            .continuous_effects
            .iter()
            .any(|e| matches!(e.kind, ContinuousEffectKind::ControlChange { .. }))
            || s.objects.values().any(|o| {
                can_be_controlled(o) && (o.base_controller.is_some() || taken_by(s, o).is_some())
            });
        if !concerned {
            return;
        }
        let changes = changes(s);
        // Rule 506.4: a permanent whose controller changes is removed from
        // combat.
        for (id, ..) in &changes {
            combat::remove_from_combat(s, *id);
        }
        for (id, from, to) in &changes {
            let Some(o) = s.object_mut(*id) else { continue };
            o.base_controller.get_or_insert(*from);
            o.controller = *to;
            // Rule 302.6: not its controller's since the turn began.
            o.summoning_sick = true;
            // Rule 110.2b: a spell is its new controller's on the stack
            // too: it resolves for them (608.2), and a permanent spell
            // enters under their control (608.3a).
            for entry in s.stack.iter_mut() {
                if matches!(entry.source, StackSource::Spell(x) if x == *id) {
                    entry.controller = *to;
                }
            }
        }
        forget_unneeded_defaults(s);
        if changes.is_empty() {
            return;
        }
        for (id, from, to) in &changes {
            triggers::lost_control(s, *id, *from);
            s.log(msg!(
                "log-gains-control",
                player = s.player_arg(*to),
                card = s.name_arg(*id)
            ));
        }
        // Rule 603.2: "whenever [a player] gains control of a permanent".
        triggers::fire_together(
            s,
            changes
                .iter()
                .map(|(id, from, to)| crate::event::GameEvent::ControlChanged {
                    object: *id,
                    player: *to,
                    from: *from,
                })
                .collect(),
        );
        // Rule 611.2b: "for as long as you control" durations end.
        zones::end_lapsed_durations(s);
    }
}

/// `base_controller` is kept only while an effect applies to the object.
fn forget_unneeded_defaults(s: &mut GameState) {
    let affected: Vec<ObjectId> = s
        .continuous_effects
        .iter()
        .filter(|e| matches!(e.kind, ContinuousEffectKind::ControlChange { .. }))
        .flat_map(|e| e.affected.iter().copied())
        .chain(s.permanents().filter_map(|a| Some(taken_by(s, a)?.0)))
        .collect();
    let unneeded: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| {
            can_be_controlled(o) && o.base_controller.is_some() && !affected.contains(&o.id)
        })
        .map(|o| o.id)
        .collect();
    for id in unneeded {
        if let Some(o) = s.object_mut(id) {
            o.base_controller = None;
        }
    }
}

/// States saved before control-changing effects were continuous effects in
/// their own right had `ControlChange { previous }`, naming who got control
/// back as it ended (read now as `player`), including for a stealing Aura,
/// and no `base_controller`: each effect gave control to the one the next
/// took it from, the last to the current controller.
pub(crate) fn update_older_save(s: &mut GameState) {
    let mut later: Controllers = BTreeMap::new();
    let mut defaults: Controllers = BTreeMap::new();
    for e in s.continuous_effects.iter_mut().rev() {
        let ContinuousEffectKind::ControlChange { player } = &mut e.kind else {
            continue;
        };
        let Some(o) = e.affected.first().and_then(|id| s.objects.get(id)) else {
            continue;
        };
        if o.base_controller.is_some() {
            continue;
        }
        let previous = *player;
        *player = later.insert(o.id, previous).unwrap_or(o.controller);
        defaults.insert(o.id, previous);
    }
    if defaults.is_empty() {
        return;
    }
    s.continuous_effects.retain(|e| {
        !(matches!(e.kind, ContinuousEffectKind::ControlChange { .. })
            && matches!(e.duration, Duration::WhileAttached(_)))
    });
    for (id, player) in defaults {
        if let Some(o) = s.object_mut(id) {
            o.base_controller = Some(player);
        }
    }
}
