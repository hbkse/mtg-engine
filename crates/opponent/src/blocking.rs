//! How the opponent blocks: a fixed policy, here for a client that plays
//! against it (`opponent_blocks` in `wasm/`) and for a solver alike, so the
//! solver faces exactly what the player faces.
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

use mtg_engine_core::action::{BlockDeclaration, DamageAssignment, Payment};
use mtg_engine_core::player::PlayerStatus;
use mtg_engine_core::queries::BlockOption;
use mtg_engine_core::state::Decision;
use mtg_engine_core::state::GameStatus;
use mtg_engine_core::target::Target;
use mtg_engine_core::turn::Step;
use mtg_engine_core::{
    ApplyFlags, GameAction, GameState, InvalidAction, ObjectId, PlayerId, queries,
};

/// Who attacks, and who blocks.
const YOU: PlayerId = PlayerId(0);
const OPP: PlayerId = PlayerId(1);

/// `apply`, adding to the game's card table any definition it asks for
/// (`apply_with_cards` from the registry), as the WebAssembly bindings do.
fn apply(
    s: &GameState,
    action: GameAction,
    flags: &ApplyFlags,
) -> Result<GameState, InvalidAction> {
    mtg_engine_core::apply_with_cards(s, action, flags, &mtg_engine_core::card_table::Registry)
}

/// The opponent never gets priority: the engine passes it for them.
fn flags() -> ApplyFlags {
    ApplyFlags::auto_pass(&[OPP])
}

/// At most this many ways to block are compared.
pub const MAX_OPTIONS: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Score {
    survives: i32,
    trade: i32,
    damage: i32,
    blockers: usize,
}

/// The opponent's best blocks for the attack in progress (`state` asks them
/// to declare blockers).
pub fn choose_blocks(state: &GameState) -> Vec<BlockDeclaration> {
    let could = queries::block_options(state, OPP);
    if could.is_empty() {
        return vec![];
    }
    let mut best: Option<(Vec<BlockDeclaration>, Score)> = None;
    for blocks in options(&could) {
        if let Some(score) = evaluate(state, &blocks)
            && best.as_ref().is_none_or(|(_, b)| better(&score, b))
        {
            best = Some((blocks, score));
        }
    }
    best.map(|(b, _)| b).unwrap_or_default()
}

/// The opponent's answer to the `DeclareBlockers` decision `state` asks of
/// them (rule 509.1), `None` when it asks no such thing. Blocks another
/// player chose for their creatures, with a cost to block (509.1d-f), they
/// pay for or refuse, whichever is better by the policy (refusing, among
/// equals); when an effect has them choose another player's blocks, none.
pub fn opponent_blocks(state: &GameState) -> Option<Vec<BlockDeclaration>> {
    let Some(Decision::DeclareBlockers {
        player,
        defending,
        proposed,
    }) = &state.pending
    else {
        return None;
    };
    if !proposed.is_empty() {
        let pay = evaluate(state, proposed);
        let refuse = evaluate(state, &[]);
        return Some(match (pay, refuse) {
            (Some(p), Some(r)) if better(&p, &r) => proposed.clone(),
            (Some(_), None) => proposed.clone(),
            _ => vec![],
        });
    }
    Some(if defending.unwrap_or(*player) == OPP {
        choose_blocks(state)
    } else {
        vec![]
    })
}

/// `state` once the opponent declared their blocks ([`opponent_blocks`]).
pub fn opponent_declares_blocks(state: &GameState) -> Result<GameState, String> {
    let blocks = opponent_blocks(state).ok_or("no blockers to declare")?;
    declare_blocks(state, &blocks)
}

/// Every assignment of blockers to attackers (or to nothing), fewest blocks
/// first: the n-th option reads n as a number whose digits are the blockers'
/// choices, the first blocker's the lowest (0: no block, then the attackers
/// it could block in order); a stable sort by the number of blocks keeps
/// that order among equals.
fn options(could: &[BlockOption]) -> Vec<Vec<BlockDeclaration>> {
    let ways = could.iter().fold(1usize, |ways, option| {
        ways.saturating_mul(option.attackers.len() + 1)
    });
    let total = ways.min(MAX_OPTIONS);
    let mut out: Vec<Vec<BlockDeclaration>> = Vec::with_capacity(total);
    for n in 0..total {
        let mut blocks = vec![];
        let mut rest = n;
        for BlockOption {
            blocker, attackers, ..
        } in could
        {
            let pick = rest % (attackers.len() + 1);
            rest /= attackers.len() + 1;
            if pick > 0 {
                blocks.push(BlockDeclaration {
                    blocker: *blocker,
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
        // Not for want of a payment: no way to pay would help.
        Err(e @ InvalidAction::IllegalBlocker { .. }) => Err(e.to_string()),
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
        if matches!(s.status, GameStatus::Finished { .. }) || !COMBAT.contains(&s.turn.step) {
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
            // The damage is dealt and nothing waits: passing would only end
            // combat.
            None if s.turn.step == Step::CombatDamage && s.stack.is_empty() => break,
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
/// one with the least power, the first of those alike. As a client fills it
/// in for the player.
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
