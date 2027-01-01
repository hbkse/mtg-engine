//! Attackers and blockers made, changed and taken out of combat.

use super::super::Progress;
use super::super::context::{object_ids, objects_as_known, players};
use super::{attack_into_combat, set_attacking};
use crate::effect::Effect;
use crate::engine::zones;
use crate::i18n::msg;
use crate::ids::ObjectId;
use crate::state::{EffectChoice, GameState, ResolutionContext};

/// Follows one of the instructions `super::step` sends here.
pub(super) fn follow(s: &mut GameState, effect: &Effect, ctx: &mut ResolutionContext) -> Progress {
    match effect {
        Effect::PutIntoCombatAttacking(what)
        | Effect::PutIntoCombatAttackingPlayerOrPlaneswalker { what, .. } => {
            let of = match effect {
                Effect::PutIntoCombatAttackingPlayerOrPlaneswalker { player, .. } => {
                    let Some(p) = players(s, ctx, *player).first().copied() else {
                        s.entering_attacking = None;
                        return Progress::Continue;
                    };
                    Some(p)
                }
                _ => None,
            };
            // Rule 508.4: those that entered attacking with a choice of
            // what to attack are asked now, with the rest.
            let entered = s.entering_attacking.take().unwrap_or_default().to_choose;
            let creatures: Vec<ObjectId> = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| {
                    can_enter_combat_attacking(s, *id)
                        || (entered.contains(id) && s.object(*id).is_some_and(|o| o.is_attacking()))
                })
                .collect();
            if let Some((player, choice)) = attack_into_combat(s, creatures, of) {
                return Progress::Pause { player, choice };
            }
        }
        Effect::PutIntoCombatBlocking { what, attacker } => {
            let Some(attacker) = object_ids(s, ctx, attacker).first().copied() else {
                return Progress::Continue;
            };
            let mut blocks = vec![];
            let mut newly_blocked = vec![];
            for blocker in object_ids(s, ctx, what) {
                // Rule 509.4a: the attacker must still be attacking the
                // blocker's controller (or their planeswalker); 506.3e: a
                // creature that can't block it this way never blocks.
                let defending = s
                    .object(attacker)
                    .and_then(|o| o.attacking)
                    .and_then(|t| crate::engine::combat::attack_target_controller(s, t));
                // Rule 506.3g: a battle never becomes a blocking creature
                // (that part of the effect does nothing).
                let battle = s
                    .characteristics_arc(blocker)
                    .is_some_and(|c| c.has_type(crate::card::CardType::Battle));
                let ok = s.is_creature(blocker)
                    && !battle
                    && !s.object(blocker).is_some_and(|o| o.in_combat())
                    && defending.is_some()
                    && defending == s.object(blocker).map(|o| o.controller);
                if !ok {
                    continue;
                }
                // Rule 509.4b: requirements and restrictions on declaring
                // blockers don't apply.
                s.object_mut(blocker).unwrap().blocking = vec![attacker];
                let obj = s.object_mut(attacker).unwrap();
                if !obj.blocked {
                    obj.blocked = true;
                    newly_blocked.push(attacker);
                }
                s.log(msg!(
                    "log-is-blocking",
                    blocker = s.name_arg(blocker),
                    attacker = s.name_arg(attacker)
                ));
                blocks.push((blocker, attacker));
            }
            if !blocks.is_empty() {
                // Rule 702.22h.
                crate::mechanics::banding::spread_blocks(s, &mut blocks, &mut newly_blocked);
                crate::engine::combat::fire_blocks(s, blocks, false, newly_blocked);
            }
        }
        Effect::ReselectAttacked(what) => {
            // Rule 508.7: for each of them, in turn.
            let creatures = object_ids(s, ctx, what)
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_attacking()))
                .collect();
            if let Some((_, choice)) = attack_into_combat(s, creatures, None) {
                // The one reselecting chooses, whoever controls them.
                return Progress::Pause {
                    player: ctx.controller,
                    choice,
                };
            }
        }
        // Rule 508.7: with two players, a creature attacking a player has no
        // other to attack, and that player may be chosen again.
        Effect::ReselectAttackedPlayer(_) => {}
        Effect::RemoveFromCombat(what) => {
            // Rule 506.4: removed from combat.
            for id in object_ids(s, ctx, what) {
                if s.object(id).is_some_and(|o| o.in_combat()) {
                    crate::engine::combat::remove_from_combat(s, id);
                    s.log(msg!("log-removed-from-combat", card = s.name_arg(id)));
                }
            }
        }
        // Rules 506.4 / 509.1h.
        Effect::RemoveFromCombatAndUnblock(what) => {
            for id in object_ids(s, ctx, what) {
                let Some(blocking) = s
                    .object(id)
                    .filter(|o| o.in_combat())
                    .map(|o| o.blocking.clone())
                else {
                    continue;
                };
                crate::engine::combat::remove_from_combat(s, id);
                s.log(msg!("log-removed-from-combat", card = s.name_arg(id)));
                let events = s
                    .history
                    .window(crate::event::Window::ThisCombat, ctx.controller)
                    .into_owned();
                for attacker in blocking {
                    let blocked_by_another = events.iter().any(|e| {
                        matches!(e, crate::event::GameEvent::Blocks { blocks, .. }
                            if blocks.iter().any(|(b, a)| *a == attacker && *b != id))
                    }) || s
                        .permanents()
                        .any(|o| o.id != id && o.blocking.contains(&attacker));
                    if !blocked_by_another
                        && let Some(o) = s.object_mut(attacker)
                        && o.is_attacking()
                    {
                        o.blocked = false;
                        s.log(msg!("log-becomes-unblocked", card = s.name_arg(attacker)));
                    }
                }
            }
        }
        // Rules 509.1h / 509.3a-d.
        Effect::BlockCreature { blocker, attacker } => {
            let attacker = object_ids(s, ctx, attacker)
                .first()
                .copied()
                .filter(|a| s.object(*a).is_some_and(|o| o.is_attacking()));
            let blockers = match attacker {
                Some(_) => object_ids(s, ctx, blocker),
                None => vec![],
            };
            let attacker = attacker.unwrap_or(ObjectId(u32::MAX));
            let mut blocks = vec![];
            for b in blockers {
                if s.object(b)
                    .is_some_and(|o| o.is_on_battlefield() && !o.blocking.contains(&attacker))
                    && s.is_creature(b)
                {
                    if let Some(o) = s.object_mut(b) {
                        o.blocking.push(attacker);
                    }
                    blocks.push((b, attacker));
                    s.log(msg!(
                        "log-effect-blocks",
                        blocker = s.name_arg(b),
                        attacker = s.name_arg(attacker)
                    ));
                }
            }
            if !blocks.is_empty() {
                let o = s.object_mut(attacker).expect("attacking");
                let mut newly_blocked = if o.blocked { vec![] } else { vec![attacker] };
                o.blocked = true;
                // Rule 702.22h.
                crate::mechanics::banding::spread_blocks(s, &mut blocks, &mut newly_blocked);
                crate::engine::combat::fire_blocks(s, blocks, true, newly_blocked);
            }
        }
        Effect::BecomeBlocked(what) => {
            // Rule 509.1h: an effect makes an attacker blocked.
            let mut newly_blocked = vec![];
            for id in object_ids(s, ctx, what) {
                if let Some(o) = s.object_mut(id)
                    && o.is_attacking()
                    && !o.blocked
                {
                    o.blocked = true;
                    newly_blocked.push(id);
                }
            }
            if !newly_blocked.is_empty() {
                // Rule 702.22i.
                crate::mechanics::banding::spread_blocks(s, &mut vec![], &mut newly_blocked);
                crate::engine::combat::fire_blocks(s, vec![], false, newly_blocked);
            }
        }
        // Rules 702.49c / 508.4 / 508.4a.
        Effect::PutIntoCombatAttackingAs { what, like } => {
            s.entering_attacking = None;
            let target = objects_as_known(s, ctx, like)
                .first()
                .and_then(|id| s.last_known_object(*id))
                .and_then(|o| o.attacking);
            if let Some(target) = target {
                for id in object_ids(s, ctx, what) {
                    if can_enter_combat_attacking(s, id)
                        && zones::attack_target_still_there(s, id, target)
                    {
                        set_attacking(s, id, target);
                    }
                }
            }
        }
        Effect::PutIntoCombatAttackingPlayer { what, player } => {
            s.entering_attacking = None;
            // Rule 508.4b: the player must still be in the game (and an
            // opponent of the creature's controller).
            if let Some(p) = players(s, ctx, *player).first().copied()
                && s.player(p).in_game()
            {
                for id in object_ids(s, ctx, what) {
                    if can_enter_combat_attacking(s, id)
                        && s.object(id).is_some_and(|o| o.controller != p)
                    {
                        set_attacking(s, id, crate::object::AttackTarget::Player(p));
                    }
                }
            }
        }
        // Rule 508.7.
        Effect::NowAttackingPlayer { what, player } => {
            if let Some(p) = players(s, ctx, *player).first().copied()
                && s.player(p).in_game()
            {
                for id in object_ids(s, ctx, what) {
                    if s.object(id)
                        .is_some_and(|o| o.is_attacking() && o.controller != p)
                    {
                        set_attacking(s, id, crate::object::AttackTarget::Player(p));
                    }
                }
            }
        }
        // Rule 508.4: the effect says what it can be attacking.
        Effect::PutIntoCombatAttackingSameAsOneOf { what, attackers } => {
            use crate::object::AttackTarget;
            let Some(creature) = object_ids(s, ctx, what)
                .first()
                .copied()
                .filter(|id| can_enter_combat_attacking(s, *id))
            else {
                return Progress::Continue;
            };
            let mut options: Vec<AttackTarget> = vec![];
            for id in object_ids(s, ctx, attackers) {
                if let Some(target) = s.object(id).and_then(|o| o.attacking)
                    && matches!(
                        target,
                        AttackTarget::Player(_) | AttackTarget::Planeswalker(_)
                    )
                    && !options.contains(&target)
                    && zones::attack_target_still_there(s, creature, target)
                {
                    options.push(target);
                }
            }
            match options.len() {
                0 => {}
                1 => set_attacking(s, creature, options[0]),
                _ => {
                    return Progress::Pause {
                        player: ctx.controller,
                        choice: EffectChoice::AttackTarget {
                            creatures: vec![creature],
                            options,
                            of: None,
                        },
                    };
                }
            }
        }
        Effect::ExchangeBlocks(what) => {
            if let [a, b] = object_ids(s, ctx, what)[..] {
                crate::engine::combat::exchange_blocks(s, a, b);
            }
        }
        Effect::NoLongerGoaded(what) => {
            let ids = object_ids(s, ctx, what);
            crate::mechanics::goad::end_goading(s, &ids);
        }
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rules 506.3a-c: whether a permanent put onto the battlefield attacking
/// (or stated to be attacking) really becomes an attacking creature: it
/// must be a creature, not already in combat, controlled by the attacking
/// player, during combat.
fn can_enter_combat_attacking(s: &GameState, id: ObjectId) -> bool {
    use crate::turn::Step;
    let in_combat = crate::lookups::step_now(s, |now| {
        matches!(
            now,
            Step::DeclareAttackers
                | Step::DeclareBlockers
                | Step::FirstStrikeCombatDamage
                | Step::CombatDamage
                | Step::EndOfCombat
        )
    });
    in_combat
        && s.is_creature(id)
        // Rule 506.3g: a battle never becomes an attacking creature.
        && !s
            .characteristics_arc(id)
            .is_some_and(|c| c.has_type(crate::card::CardType::Battle))
        && s.object(id)
            .is_some_and(|o| o.controller == s.turn.active_player && !o.in_combat())
}
