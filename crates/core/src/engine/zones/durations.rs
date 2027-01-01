//! Effects that last for a time, and their end (rules 611.2, 610.3).

use super::{finish_simultaneous_entries, move_object, move_to_battlefield};
use crate::effect::PlayUntil;
use crate::engine::asker::Asker;
use crate::engine::control;
use crate::event::GameEvent;
use crate::ids::ObjectId;
use crate::state::{ContinuousEffectKind, Duration, GameState};
use crate::zone::Zone;

/// Rule 610.3: cards exiled "until this leaves the battlefield" return
/// under their owners' control (610.3c).
pub(super) fn return_exiled_with(s: &mut GameState, exiled: &[ObjectId]) {
    s.until_returns.extend(exiled.iter().copied());
}

/// Rule 610.3: `event` was just recorded: the cards exiled until an event
/// like it return (`Effect::ExileUntilEvent`).
pub(crate) fn end_exiles_until(s: &mut GameState, event: &GameEvent) {
    let mut i = 0;
    while i < s.exiled_until.len() {
        let e = &s.exiled_until[i];
        let asker = Asker::new(e.controller, Some(e.source));
        if crate::engine::history::live_hits(s, &e.until, event, asker).is_empty() {
            i += 1;
        } else {
            let e = s.exiled_until.remove(i);
            return_exiled_with(s, &e.cards);
        }
    }
}

/// Rules 610.3 / 610.3c-d: returns the cards whose "until" duration ended.
/// Returns created by simultaneous events (one instruction destroying
/// several such permanents, one batch of state-based actions) are
/// themselves simultaneous: the cards all enter, then their "enters"
/// abilities trigger, each seeing the others enter. Rules 610.4 / 610.4d:
/// permanents phased out "until" then phase in together.
pub(crate) fn return_until_exiled(s: &mut GameState) -> bool {
    if s.until_returns.is_empty() || s.simultaneous_entries.is_some() {
        return false;
    }
    let returns = std::mem::take(&mut s.until_returns);
    let (phased, cards): (Vec<ObjectId>, Vec<ObjectId>) = returns
        .into_iter()
        .partition(|id| s.object(*id).is_some_and(|o| o.phased_out.is_some()));
    crate::mechanics::phasing::until_ended(s, &phased);
    s.simultaneous_entries = Some(vec![]);
    for card in cards {
        let Some((owner, from)) = s
            .object(card)
            .filter(|o| o.zone == Zone::Exile)
            .map(|o| (o.owner, o.entered_from))
        else {
            continue;
        };
        // Rule 610.3: back to its previous zone (a card exiled from a hand
        // returns to its owner's hand); 610.3c: a permanent returns under
        // its owner's control.
        match from {
            Some(Zone::Hand(_)) => {
                move_object(s, card, Zone::Hand(owner));
            }
            Some(Zone::Graveyard(_)) => {
                move_object(s, card, Zone::Graveyard(owner));
            }
            _ => {
                move_to_battlefield(s, card, owner, false);
            }
        }
    }
    finish_simultaneous_entries(s);
    true
}

/// Rules 611.2a-b / 613.1b / 707.2: ends the continuous effects whose
/// duration matches `ends`: a permanent is controlled by whoever the
/// control-changing effects left say, a copy effect's has the values it had
/// without it again, and the rest simply stop applying.
pub(crate) fn end_effects(s: &mut GameState, ends: impl Fn(&Duration) -> bool) {
    end_effects_where(s, |e| ends(&e.duration));
    // Rule 603.7b: and the delayed triggered abilities lasting as long.
    s.delayed_triggers.retain(|d| {
        !matches!(&d.at, crate::state::DelayedAt::WheneverForAsLongAs {
            duration: Some(duration),
            ..
        } if ends(duration))
    });
}

/// Rule 116.2c: the continuous effects named `key` end, as their
/// controller paid to end them.
pub(crate) fn end_keyed_effects(s: &mut GameState, key: u64) {
    end_effects_where(s, |e| e.key == Some(key));
    end_lapsed_durations(s);
    control::settle(s);
}

/// `end_effects` for the effects matching `ends`.
pub(crate) fn end_effects_where(
    s: &mut GameState,
    ends: impl Fn(&crate::state::ContinuousEffect) -> bool,
) {
    if !s.continuous_effects.iter().any(&ends) {
        return;
    }
    // Rule 613.7: an object's copy effects each keep the values it had
    // before them. When one ends under a later one, the later one still
    // decides, and what comes back as that ends is what this one replaced.
    let mut ended = vec![];
    s.continuous_effects.retain(|e| {
        if ends(e) {
            ended.push(e.clone());
        }
        !ends(e)
    });
    for e in ended.into_iter().rev() {
        // Rule 113.1b: a player no longer has the abilities it gave.
        if let ContinuousEffectKind::PlayerAbilities { holder } = e.kind {
            s.command.retain(|c| *c != holder);
            s.objects.remove(&holder);
            continue;
        }
        let ContinuousEffectKind::CopyEnds {
            card,
            original,
            choices,
            components,
        } = e.kind
        else {
            continue;
        };
        let Some(id) = e.affected.first().copied() else {
            continue;
        };
        let later = s.continuous_effects.iter_mut().find(|l| {
            l.timestamp > e.timestamp
                && l.affected.first() == Some(&id)
                && matches!(l.kind, ContinuousEffectKind::CopyEnds { .. })
        });
        if let Some(later) = later {
            later.kind = ContinuousEffectKind::CopyEnds {
                card,
                original,
                choices,
                components,
            };
        } else if let Some(obj) = s.object_mut(id)
            && obj.is_on_battlefield()
        {
            crate::mechanics::merge::copy_ended(
                obj,
                *card,
                original.map(|o| *o),
                components,
                *choices,
            );
        }
    }
    // Rule 613.1b: control goes to whoever the effects left say.
    control::settle(s);
}

/// Rule 611.2b: whether a "for as long as" duration holds now (other
/// durations always do until their end is reached).
pub(crate) fn duration_holds(s: &GameState, d: &Duration) -> bool {
    match d {
        Duration::WhileOnBattlefield(id) => s.object(*id).is_some_and(|o| o.is_on_battlefield()),
        // Rules 611.2b / 708.2: ends as it's turned face down. Rule 702.26f:
        // no "for as long as" duration, so phasing out doesn't end it.
        Duration::UntilTurnedFaceDown(id) => s
            .object(*id)
            .is_some_and(|o| matches!(o.zone, Zone::Battlefield | Zone::PhasedOut) && !o.face_down),
        Duration::WhileControlledBy { object, player } => s
            .object(*object)
            .is_some_and(|o| o.is_on_battlefield() && o.controller == *player),
        Duration::WhileMonarch(player) => s.monarch == Some(*player),
        // Rule 611.2b: judged now, never by last known information (400.7).
        Duration::WhileMatches {
            object,
            filter,
            controller,
            source,
            this_turn: _,
        } => {
            s.object(*object).is_some()
                && crate::engine::targets::object_matches(
                    s,
                    filter,
                    *object,
                    Asker::new(*controller, Some(*source)),
                )
        }
        // Checked between resolutions: once it has begun to resolve it's
        // done, and one that left the stack never will.
        Duration::WhileResolving { spell, began } => {
            s.paused_resolution.is_some() || (!began && s.is_spell_on_stack(*spell))
        }
        _ => true,
    }
}

/// Rule 611.2b: ends the "for as long as" effects and play permissions
/// whose condition no longer holds: their source left the battlefield or
/// changed controller, or (607.2a) exiled another card with it.
pub(crate) fn end_lapsed_durations(s: &mut GameState) {
    // Rule 611.2b: and those of abilities waiting on the stack.
    crate::engine::resolve::end_lapsed_stack_durations(s);
    // Rule 702.95e: soulbond pairings end the same way.
    crate::mechanics::soulbond::end_broken_pairs(s);
    // Rule 611.2b: "it can't phase in for as long as ..." too.
    crate::mechanics::phasing::end_lapsed_holds(s);
    // Rule 701.54a: a Ring-bearer another player gained control of isn't one.
    crate::mechanics::ring::end_lost_bearers(s);
    // Rules 603.7b / 611.2b: a "for as long as" delayed triggered ability
    // whose duration is over is gone.
    let lapsed_delayed: Vec<bool> = s
        .delayed_triggers
        .iter()
        .map(|d| match &d.at {
            crate::state::DelayedAt::WheneverForAsLongAs {
                duration: Some(duration),
                ..
            } => !duration_holds(s, duration),
            _ => false,
        })
        .collect();
    if lapsed_delayed.contains(&true) {
        let mut lapsed = lapsed_delayed.into_iter();
        s.delayed_triggers
            .retain(|_| !lapsed.next().unwrap_or(false));
    }
    let lapsed: Vec<Duration> = s
        .continuous_effects
        .iter()
        .map(|e| &e.duration)
        .filter(|d| !duration_holds(s, d))
        .cloned()
        .collect();
    if !lapsed.is_empty() {
        end_effects(s, |d| lapsed.contains(d));
    }
    let ended: Vec<usize> = s
        .play_permissions
        .iter()
        .enumerate()
        .filter(|(_, p)| match (p.until, p.source) {
            (PlayUntil::WhileYouControlSource, Some(source)) => !duration_holds(
                s,
                &Duration::WhileControlledBy {
                    object: source,
                    player: p.player,
                },
            ),
            // Rule 611.2b: the source left the battlefield.
            (PlayUntil::WhileSourceOnBattlefield, Some(source)) => {
                !duration_holds(s, &Duration::WhileOnBattlefield(source))
            }
            // Another card was exiled with the source after this one.
            (PlayUntil::UntilSourceExilesAnother, Some(source)) => {
                s.object(source).is_some_and(|o| {
                    o.exiled_with
                        .iter()
                        .position(|c| *c == p.card)
                        .is_some_and(|i| i + 1 < o.exiled_with.len())
                })
            }
            _ => false,
        })
        .map(|(i, _)| i)
        .collect();
    for i in ended.into_iter().rev() {
        s.play_permissions.remove(i);
    }
}
