//! How the opponent blocks: a fixed policy, step by step as the client
//! plays it, so the solver faces exactly what the player faces.
//!
//! Every legal way to block is tried (each untapped creature blocks one
//! attacker or stays back), and combat is played out with the engine with
//! nobody casting anything, so first strike, deathtouch, trample, lifelink
//! and combat triggers all count. The opponent picks, in order of priority:
//!   1. surviving combat (when they can't, the least damage taken),
//!   2. the best trade: the value of your creatures that die minus the
//!      value of theirs (a creature's value is its printed power plus
//!      toughness),
//!   3. the least damage taken,
//!   4. the fewest blockers,
//!
//! and among equals the first in a fixed order (no blocks first, then the
//! earliest blocker on the earliest attacker, by battlefield order). At
//! most [`MAX_OPTIONS`] ways to block are compared.
//!
//! `solve --replay` checks it against a puzzle's stored solutions: each must
//! still win.

use mtg_engine_core::action::{BlockDeclaration, DamageAssignment, Payment};
use mtg_engine_core::card::CardType;
use mtg_engine_core::player::PlayerStatus;
use mtg_engine_core::state::Decision;
use mtg_engine_core::target::Target;
use mtg_engine_core::turn::Step;
use mtg_engine_core::{GameAction, GameState, ObjectId, queries};

use crate::play::apply;

use crate::play::{OPP, YOU, flags};

/// At most this many ways to block are compared (as the client does).
pub const MAX_OPTIONS: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Score {
    survives: i32,
    trade: i32,
    damage: i32,
    blockers: usize,
}

/// The opponent's blocks for the attack in progress (`state` asks them to
/// declare blockers).
pub fn choose_blocks(state: &GameState) -> Vec<BlockDeclaration> {
    let attackers: Vec<ObjectId> = state
        .battlefield
        .iter()
        .copied()
        .filter(|id| state.object(*id).is_some_and(|o| o.attacking.is_some()))
        .collect();
    let view = queries::board_view(state);
    let blockers: Vec<ObjectId> = state
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            state.object(*id).is_some_and(|o| {
                o.controller == OPP
                    && !o.tapped
                    && view
                        .get(&id.0)
                        .is_some_and(|v| v.types.contains(&CardType::Creature))
            })
        })
        .collect();
    if attackers.is_empty() || blockers.is_empty() {
        return vec![];
    }
    let mut best: Option<(Vec<BlockDeclaration>, Score)> = None;
    for blocks in options(&blockers, &attackers) {
        if let Some(score) = evaluate(state, &blocks)
            && best.as_ref().is_none_or(|(_, b)| better(&score, b))
        {
            best = Some((blocks, score));
        }
    }
    best.map(|(b, _)| b).unwrap_or_default()
}

/// The opponent's answer to a `DeclareBlockers` decision of theirs (rule
/// 509.1).
pub fn opponent_declares_blocks(state: &GameState) -> Result<GameState, String> {
    let Some(Decision::DeclareBlockers {
        player,
        defending,
        proposed,
    }) = &state.pending
    else {
        return Err("no blockers to declare".into());
    };
    if !proposed.is_empty() {
        let pay = evaluate(state, proposed);
        let refuse = evaluate(state, &[]);
        let chosen = match (pay, refuse) {
            (Some(p), Some(r)) if better(&p, &r) => proposed.clone(),
            (Some(_), None) => proposed.clone(),
            _ => vec![],
        };
        return declare_blocks(state, &chosen);
    }
    if defending.unwrap_or(*player) != OPP {
        return declare_blocks(state, &[]);
    }
    declare_blocks(state, &choose_blocks(state))
}

/// Every assignment of blockers to attackers (or to nothing), fewest blocks
/// first, in the client's order: the n-th option reads n in base
/// (attackers + 1), the first blocker the lowest digit (0: no block); a
/// stable sort by the number of blocks keeps that order among equals.
fn options(blockers: &[ObjectId], attackers: &[ObjectId]) -> Vec<Vec<BlockDeclaration>> {
    let choices = attackers.len() + 1;
    let mut total: usize = 1;
    for _ in blockers {
        total = total.saturating_mul(choices);
        if total >= MAX_OPTIONS {
            total = MAX_OPTIONS;
            break;
        }
    }
    let total = total.min(MAX_OPTIONS);
    let mut out: Vec<Vec<BlockDeclaration>> = Vec::with_capacity(total);
    for n in 0..total {
        let mut blocks = vec![];
        let mut rest = n;
        for &blocker in blockers {
            let pick = rest % choices;
            rest /= choices;
            if pick > 0 {
                blocks.push(BlockDeclaration {
                    blocker,
                    attacker: attackers[pick - 1],
                });
            }
        }
        out.push(blocks);
    }
    out.sort_by_key(|b| b.len());
    out
}

fn better(a: &Score, b: &Score) -> bool {
    if a.survives != b.survives {
        return a.survives > b.survives;
    }
    // Dead whatever they do: the least damage.
    if a.survives == 0 && a.damage != b.damage {
        return a.damage < b.damage;
    }
    if a.trade != b.trade {
        return a.trade > b.trade;
    }
    if a.damage != b.damage {
        return a.damage < b.damage;
    }
    a.blockers < b.blockers
}

/// Declares the opponent's blocks; a block with a cost (rule 509.1d) is paid
/// with their mana, auto-paid.
pub fn declare_blocks(state: &GameState, blocks: &[BlockDeclaration]) -> Result<GameState, String> {
    let action = GameAction::DeclareBlockers {
        player: OPP,
        blockers: blocks.to_vec(),
        payment: Payment::default(),
    };
    match apply(state, action.clone(), &flags()) {
        Ok(s) => Ok(s),
        Err(e) if blocks.is_empty() => Err(e.to_string()),
        Err(_) => {
            let paid = queries::auto_payment(state, &action)?;
            apply(state, paid, &flags()).map_err(|e| e.to_string())
        }
    }
}

/// The outcome of combat with these blocks, or `None` if they're illegal.
fn evaluate(state: &GameState, blocks: &[BlockDeclaration]) -> Option<Score> {
    let s = declare_blocks(state, blocks).ok()?;
    let s = finish_combat(s);
    let lost = |player| -> i32 {
        state
            .battlefield
            .iter()
            .filter(|id| {
                state.object(**id).is_some_and(|o| o.controller == player)
                    && !s.battlefield.contains(id)
            })
            .map(|id| value(state, *id))
            .sum()
    };
    let opp_lost = s.player(OPP).status == PlayerStatus::Lost;
    Some(Score {
        survives: if opp_lost { 0 } else { 1 },
        trade: lost(YOU) - lost(OPP),
        damage: state.player(OPP).life - s.player(OPP).life,
        blockers: blocks.len(),
    })
}

/// A creature's value: its printed power plus toughness.
fn value(s: &GameState, id: ObjectId) -> i32 {
    s.object(id).map_or(0, |o| {
        o.card.power.unwrap_or(0) + o.card.toughness.unwrap_or(0)
    })
}

const COMBAT: [Step; 3] = [
    Step::DeclareBlockers,
    Step::FirstStrikeCombatDamage,
    Step::CombatDamage,
];

/// Plays out the rest of combat with nobody doing anything.
fn finish_combat(state: GameState) -> GameState {
    let mut s = state;
    for _ in 0..40 {
        if crate::play::is_over(&s) || !COMBAT.contains(&s.turn.step) {
            break;
        }
        let action = match &s.pending {
            Some(d @ Decision::AssignCombatDamage { player, .. }) => {
                GameAction::AssignCombatDamage {
                    player: *player,
                    assignment: sensible_assignment(&s, d),
                }
            }
            Some(_) => break,
            None if s.priority == Some(YOU) => GameAction::pass(YOU),
            None => break,
        };
        match apply(&s, action, &flags()) {
            Ok(next) => s = next,
            Err(_) => break,
        }
    }
    s
}

/// How a player assigns combat damage without thinking twice: their own
/// creature's as usual ([`usual_assignment`]); one they assign for the
/// other player (banding, 702.22j-k) all to one of the creatures it fights,
/// so that as little as possible dies: one that survives it, or else the
/// one with the least power, the first of those alike. As the
/// client does it.
pub fn sensible_assignment(s: &GameState, decision: &Decision) -> Vec<DamageAssignment> {
    let Decision::AssignCombatDamage {
        player,
        attacker,
        amount,
        blockers,
        ..
    } = decision
    else {
        return vec![];
    };
    let theirs = s.object(*attacker).is_some_and(|o| o.controller != *player);
    let spared = blockers
        .iter()
        .min_by_key(|(id, lethal)| (*lethal <= *amount, s.power(*id).unwrap_or(0)));
    match spared {
        Some((id, _)) if theirs => vec![DamageAssignment {
            target: Target::Object(*id),
            amount: *amount,
        }],
        _ => usual_assignment(decision),
    }
}

/// Lethal damage to each blocker in order, the rest trampling over (or to
/// the last blocker).
pub fn usual_assignment(decision: &Decision) -> Vec<DamageAssignment> {
    let Decision::AssignCombatDamage {
        amount,
        blockers,
        trample_to,
        over_planeswalker,
        ..
    } = decision
    else {
        return vec![];
    };
    let mut left = *amount;
    let mut out: Vec<DamageAssignment> = vec![];
    for (id, lethal) in blockers {
        let n = left.min(*lethal);
        left -= n;
        out.push(DamageAssignment {
            target: Target::Object(*id),
            amount: n,
        });
    }
    if left > 0 {
        match trample_to {
            // Rule 702.19c: past the planeswalker, its controller.
            Some(t) if let Some((first, player)) = over_planeswalker => {
                let n = left.min(*first);
                out.push(DamageAssignment {
                    target: *t,
                    amount: n,
                });
                out.push(DamageAssignment {
                    target: *player,
                    amount: left - n,
                });
            }
            Some(t) => out.push(DamageAssignment {
                target: *t,
                amount: left,
            }),
            None => {
                if let Some(last) = out.last_mut() {
                    last.amount += left;
                }
            }
        }
    }
    // The planeswalker it attacks may be blocking it too.
    let mut merged: Vec<DamageAssignment> = vec![];
    for a in out {
        match merged.iter_mut().find(|m| m.target == a.target) {
            Some(m) => m.amount += a.amount,
            None => merged.push(a),
        }
    }
    merged.retain(|a| a.amount > 0);
    merged
}
