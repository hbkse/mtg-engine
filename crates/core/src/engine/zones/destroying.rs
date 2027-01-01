//! Destroying, regenerating and sacrificing permanents (rules 701.8, 701.19, 701.21).

use super::{end_granted_player_abilities, move_object};
use crate::ability::{Instead, Keyword, ProposedEvent, StaticAbility};
use crate::engine::asker::Asker;
use crate::engine::replacement::{Applicable, EffectId};
use crate::engine::{replacement, triggers};
use crate::event::GameEvent;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::{ContinuousEffectKind, GameState};
use crate::target::Target;
use crate::zone::Zone;

/// Rule 701.8: destroys a permanent (indestructible permanents survive,
/// rule 702.12b). Rule 701.8b: only `Effect::Destroy` and the lethal
/// damage / deathtouch state-based actions (704.5g-h) call this: `destroy`
/// for the state-based actions (shield counters don't replace those,
/// 122.1c), `destroy_by_effect` for an effect.
pub(crate) fn destroy(s: &mut GameState, id: ObjectId) -> Option<ObjectId> {
    destroy_with(s, id, false)
}

/// Rule 701.8a: an effect destroys a permanent (`Effect::Destroy`): as
/// `destroy`, and shield counters may replace it too (122.1c).
pub(crate) fn destroy_by_effect(s: &mut GameState, id: ObjectId) -> Option<ObjectId> {
    destroy_with(s, id, true)
}

fn destroy_with(s: &mut GameState, id: ObjectId, by_effect: bool) -> Option<ObjectId> {
    let obj = s.object(id)?;
    if !obj.is_on_battlefield() {
        return None;
    }
    if indestructible_as_destroyed(s, id) {
        s.log(msg!("log-indestructible-survives", card = obj.name_arg()));
        return None;
    }
    if destruction_replaced(s, id, by_effect) {
        return None;
    }
    let obj = s.object(id)?;
    let owner = obj.owner;
    let controller = obj.controller;
    s.log(msg!("log-destroyed", card = obj.name_arg()));
    // Rule 603.2: who caused it (an effect's controller; a state-based
    // action has no cause, 701.8b).
    let cause = if by_effect {
        s.resolving_controller()
    } else {
        None
    };
    let new_id = move_object(s, id, Zone::Graveyard(owner))?;
    // Rule 701.8a: it was destroyed wherever a replacement effect put it
    // (614.6); "destroyed this way" looks back at it (603.10a).
    if let Some(last_known) = left_battlefield_as(s, new_id) {
        triggers::fire(
            s,
            GameEvent::Destroyed {
                object: new_id,
                player: controller,
                last_known,
                cause,
            },
        );
    }
    Some(new_id)
}

/// Rule 702.12b: whether `id`, which would be destroyed now, is
/// indestructible. Permanents destroyed (or put into graveyards by
/// state-based actions, 704.3) at once are judged at once, as they were just
/// before the first of them left: one that gives others indestructible still
/// does, and one that has it only without the others doesn't have it yet.
pub(crate) fn indestructible_as_destroyed(s: &GameState, id: ObjectId) -> bool {
    crate::engine::history::as_before_departures(s, id)
        .or_else(|| s.characteristics_arc(id))
        .is_some_and(|c| c.has_printed_keyword(Keyword::Indestructible))
}

/// Rule 701.19c: whether `id`, which would be destroyed now, can't be
/// regenerated: an effect says so, or an ability of a permanent there or of
/// one that left the battlefield at the same time (`replacement::static_effects`).
fn cant_be_regenerated(s: &GameState, id: ObjectId) -> bool {
    replacement::static_effects_like(s, None, |st| {
        matches!(
            st,
            StaticAbility::Restriction {
                restriction: crate::ability::Restriction::CantBeRegenerated,
                ..
            }
        )
    })
    .into_iter()
    .any(|(src, _, st)| match st {
        StaticAbility::Restriction { filter, .. } => crate::engine::targets::object_matches(
            s,
            &filter,
            id,
            Asker::new(src.controller, Some(src.id)),
        ),
        _ => false,
    })
}

/// How the permanent that just left the battlefield, now `new_id`, last
/// existed there (its zone change's record, rule 603.10a).
fn left_battlefield_as(
    s: &GameState,
    new_id: ObjectId,
) -> Option<std::sync::Arc<crate::event::LastKnown>> {
    let moves = crate::event::EventKind::ZoneChange;
    s.history.this_turn.find_last(moves, |e| match e {
        GameEvent::ZoneChange {
            object,
            from: Zone::Battlefield,
            last_known: Some(lk),
            ..
        } if *object == new_id => Some(lk.clone()),
        _ => None,
    })
}

/// One of the replacement effects that may replace a permanent's
/// destruction (rule 614.1a).
enum DestroyReplacement {
    /// The regeneration shield with this timestamp (rules 614.8, 701.19a).
    Regenerate(u64),
    /// A static ability's "regenerate it" (rule 701.19b): no shield.
    RegenerateStatic,
    /// Rule 122.1c: one or more shield counters create a single effect,
    /// "if this permanent would be destroyed as the result of an effect,
    /// instead remove a shield counter from it".
    ShieldCounter,
    /// "If [it] would be destroyed, instead [effect]"
    /// (`ProposedEvent::Destroyed`): the effect, its controller and
    /// source.
    Instead {
        effect: Box<crate::effect::Effect>,
        controller: PlayerId,
        source: ObjectId,
        /// "The next time it would be destroyed" (`Instead::NextTimeOnly`):
        /// used up once applied (611.2a).
        once: bool,
    },
}

/// Rule 616.1: the replacement effects that would replace `id`'s
/// destruction — a regeneration shield (614.8), shield counters (122.1c,
/// only for destruction by an effect), "if [it] would be destroyed,
/// instead ..." (614.1a) — in the order its controller would choose (the
/// earliest timestamp by default). The first one applied replaces the
/// event, so none of the others applies any more (614.6). An indestructible
/// permanent isn't destroyed, so none of them applies to it (702.12b; the
/// caller checks first). Returns whether the destruction was replaced.
fn destruction_replaced(s: &mut GameState, id: ObjectId, by_effect: bool) -> bool {
    let Some(controller) = s.object(id).map(|o| o.controller) else {
        return false;
    };
    let mut replaced = false;
    replacement::apply_all(
        s,
        &mut replaced,
        controller,
        Target::Object(id),
        |s, _| msg!("replacement-event-destroyed", card = s.name_arg(id)),
        |s, replaced| {
            if *replaced {
                return vec![];
            }
            let mut out = vec![];
            // Rules 614.8 / 701.19c: a regeneration shield, unless it can't
            // be regenerated.
            let cant_be_regenerated = cant_be_regenerated(s, id);
            if !cant_be_regenerated {
                // Rule 616.1: any of its shields; which of several alike is
                // used up doesn't matter.
                let mut shields: Vec<&crate::state::ContinuousEffect> = vec![];
                for e in s
                    .continuous_effects
                    .iter()
                    .filter(|e| e.affected.contains(&id) && is_regeneration_shield(&e.kind))
                {
                    if !shields.iter().any(|other| other.kind == e.kind) {
                        shields.push(e);
                    }
                }
                for shield in shields {
                    out.push(
                        Applicable::new(
                            EffectId::Resolved(shield.timestamp),
                            shield.timestamp,
                            msg!("replacement-label-regeneration-shield"),
                            DestroyReplacement::Regenerate(shield.timestamp),
                        )
                        .with_side_effects(true),
                    );
                }
            }
            // Rule 122.1c: shield counters, for destruction by an effect.
            let shield = CounterKind::shield();
            if by_effect
                && let Some(obj) = s.object(id)
                && obj.counter(&shield) > 0
            {
                out.push(
                    Applicable::new(
                        EffectId::ShieldCounters(id),
                        obj.counter_timestamp(&shield),
                        msg!("replacement-label-shield-counter", card = obj.name_arg()),
                        DestroyReplacement::ShieldCounter,
                    )
                    .with_side_effects(true),
                );
            }
            // Rules 701.19b / 701.19c: a static ability's "if [it] would be
            // destroyed, regenerate it", unless it can't be regenerated.
            for (src, index, st) in replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::Destroyed { .. })
            }) {
                if let StaticAbility::Replace {
                    event: ProposedEvent::Destroyed { what },
                    instead: Instead::Regenerate,
                } = st
                    && !cant_be_regenerated
                    && crate::engine::targets::object_matches(
                        s,
                        &what,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    )
                {
                    out.push(
                        Applicable::of_static(src, index, DestroyReplacement::RegenerateStatic)
                            .with_side_effects(true),
                    );
                }
            }
            // Rule 614.1a: "if [it] would be destroyed, instead [effect]".
            for (src, index, st) in replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::Destroyed { .. })
            }) {
                let StaticAbility::Replace {
                    event: ProposedEvent::Destroyed { what },
                    instead,
                } = st
                else {
                    continue;
                };
                let (instead, once) = match instead {
                    Instead::NextTimeOnly(inner) => (*inner, true),
                    other => (other, false),
                };
                if let Instead::Effect(effect) = instead
                    && crate::engine::targets::object_matches(
                        s,
                        &what,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    )
                {
                    out.push(
                        Applicable::of_static(
                            src,
                            index,
                            DestroyReplacement::Instead {
                                effect,
                                controller: src.controller,
                                source: src.id,
                                once,
                            },
                        )
                        .with_side_effects(true),
                    );
                }
            }
            out
        },
        |s, replaced, kind| {
            *replaced = match kind {
                DestroyReplacement::Regenerate(shield) => regenerate(s, id, shield),
                DestroyReplacement::RegenerateStatic => {
                    regenerated(s, id);
                    true
                }
                DestroyReplacement::ShieldCounter => {
                    s.log(msg!("log-shield-counter-removed", card = s.name_arg(id)));
                    crate::engine::resolve::remove_counters(s, id, &CounterKind::shield(), 1, None);
                    true
                }
                DestroyReplacement::Instead {
                    effect,
                    controller,
                    source,
                    once,
                } => {
                    s.log(msg!(
                        "log-not-destroyed-effect-instead",
                        card = s.name_arg(id),
                        source = s.name_arg(source)
                    ));
                    if once {
                        // Rules 611.2a / 614.1a: "the next time" has come.
                        end_granted_player_abilities(s, source);
                    }
                    let mut ctx = crate::state::ResolutionContext::new(controller, source);
                    ctx.roles = crate::state::Roles::about(Target::Object(id));
                    crate::engine::resolve::execute(s, &effect, &ctx);
                    true
                }
            };
        },
    );
    replaced
}

/// Permanents to be destroyed at once, in the order to do it: those with a
/// regeneration shield last, so that what dies is still blocking (or blocked
/// by) one that regenerates and leaves combat at the same time (rules 506.4,
/// 603.10a).
pub(crate) fn regenerating_last(s: &GameState, mut ids: Vec<ObjectId>) -> Vec<ObjectId> {
    ids.sort_by_key(|id| {
        s.continuous_effects
            .iter()
            .any(|e| is_regeneration_shield(&e.kind) && e.affected.contains(id))
    });
    ids
}

/// Whether the effect is a regeneration shield (rule 701.19a).
fn is_regeneration_shield(kind: &ContinuousEffectKind) -> bool {
    matches!(
        kind,
        ContinuousEffectKind::RegenerationShield | ContinuousEffectKind::RegenerationShieldThen(_)
    )
}

/// Rules 614.8 / 701.8c / 701.19a: the regeneration shield with this
/// timestamp replaces the destruction: it's used up, all damage is removed
/// from the permanent, its controller taps it and it's removed from combat,
/// then the shield does what else it does. Returns whether it regenerated.
fn regenerate(s: &mut GameState, id: ObjectId, shield: u64) -> bool {
    let Some(pos) = s
        .continuous_effects
        .iter()
        .position(|e| e.timestamp == shield && e.affected.contains(&id))
    else {
        return false;
    };
    let e = &mut s.continuous_effects[pos];
    let then = match &e.kind {
        ContinuousEffectKind::RegenerationShieldThen(then) => Some(then.clone()),
        _ => None,
    };
    e.affected.retain(|a| *a != id);
    if e.affected.is_empty() {
        s.continuous_effects.remove(pos);
    }
    regenerated(s, id);
    // Rule 614.8: "[...] if it regenerates this way".
    if let Some(then) = then {
        let mut ctx = crate::state::ResolutionContext::new(then.controller, then.source);
        ctx.targets = then.targets;
        ctx.roles = crate::state::Roles::about(Target::Object(id));
        crate::engine::resolve::execute(s, &then.then, &ctx);
    }
    true
}

/// Rules 701.19a-b: "instead remove all damage marked on [it] and its
/// controller taps it. If it's an attacking or blocking creature, remove it
/// from combat."
fn regenerated(s: &mut GameState, id: ObjectId) {
    if let Some(obj) = s.object_mut(id) {
        obj.damage = 0;
        obj.damage_by_source.clear();
        obj.deathtouch_damage = false;
    }
    crate::engine::status::tap(s, id);
    crate::engine::combat::remove_from_combat(s, id);
    s.log(msg!("log-regenerates", card = s.name_arg(id)));
    triggers::fire(s, GameEvent::Regenerated { object: id });
}

/// Rule 701.21: sacrifices a permanent.
pub(crate) fn sacrifice(s: &mut GameState, id: ObjectId) -> Option<ObjectId> {
    sacrifice_paying(s, id, None)
}

/// Sacrifices `id` (rule 701.21a) to pay the alternative cost `paying_for`
/// of a spell being cast (rule 702.119c: emerge's sacrifice), recorded with
/// the `Sacrificed` event; `sacrifice` for any other.
pub(crate) fn sacrifice_paying(
    s: &mut GameState,
    id: ObjectId,
    paying_for: Option<crate::action::AlternativeCost>,
) -> Option<ObjectId> {
    let obj = s.object(id)?;
    if !obj.is_on_battlefield() {
        return None;
    }
    let owner = obj.owner;
    let controller = obj.controller;
    // Rules 701.21a / 101.2: a permanent that can't be sacrificed stays.
    if s.cant_be_sacrificed(id) {
        s.log(msg!("log-cant-be-sacrificed", card = s.name_arg(id)));
        return None;
    }
    s.log(msg!(
        "log-sacrifices",
        player = s.player_arg(controller),
        card = s.name_arg(id)
    ));
    s.sacrificing = Some(id);
    let moved = move_object(s, id, Zone::Graveyard(owner));
    s.sacrificing = None;
    let new_id = moved?;
    // "Whenever you sacrifice [a permanent]" (looks back, rule 603.10a).
    if let Some(last_known) = left_battlefield_as(s, new_id) {
        triggers::fire(
            s,
            GameEvent::Sacrificed {
                object: new_id,
                player: controller,
                last_known,
                paying_for,
            },
        );
    }
    Some(new_id)
}
