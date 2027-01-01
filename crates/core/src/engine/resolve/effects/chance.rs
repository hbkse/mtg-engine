//! Dice and coins.

use super::super::Progress;
use super::super::context::{amount, object_ids, players};
use super::{coins_come_up_heads, times_flipped};
use crate::effect::{Amount, Effect, PlayerRef};
use crate::engine::triggers;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{GameState, ResolutionContext};
use std::collections::VecDeque;

/// Follows one of the instructions `super::step` sends here.
pub(super) fn follow(
    s: &mut GameState,
    effect: &Effect,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
) -> Progress {
    match effect {
        // Rule 706: roll, then the choice of a result (706.4) or the
        // table's row for each (706.3a).
        Effect::RollDie(die) => {
            // Rule 706.3c: "roll again" rolls as many as now.
            let mut rolling = die.clone();
            if die.count.is_some() {
                let n = crate::mechanics::dice::dice(s, ctx, die);
                rolling.count = Some(Amount::Fixed(n as i32));
            }
            ctx.rolling = Some(rolling.clone());
            let rows = crate::mechanics::dice::roll(s, ctx, &rolling);
            for row in rows.into_iter().rev() {
                queue.push_front(row);
            }
        }
        Effect::KeepResult { that, other, names } => {
            crate::mechanics::dice::keep(ctx, *that, *other, *names);
        }
        // Rule 706.8b.
        Effect::RerollStoredResults => {
            crate::mechanics::dice::reroll_stored(s, ctx);
        }
        // Rule 706.3c.
        Effect::RollAgain => {
            if let Some(die) = ctx.rolling.clone() {
                queue.push_front(Effect::RollDie(die));
            }
        }
        Effect::FlipCoins { count, called } => {
            // Rule 705.2: heads or tails, each equally likely (705.1);
            // 705.3: unless an effect says they come up heads.
            let flipper = ctx.controller;
            let count = amount(s, ctx, count).max(0) as u32;
            let coins = vec![(flipper, None); count as usize];
            let Some(up) = flip_coins(s, ctx, queue, &coins, effect, *called) else {
                return Progress::Continue;
            };
            let heads = up.iter().filter(|up| **up).count() as i32;
            ctx.last_count = Some(heads);
            if count == 0 {
                return Progress::Continue;
            }
            if *called {
                s.log(msg!(
                    "log-wins-flips",
                    player = s.player_arg(flipper),
                    count = count,
                    won = heads
                ));
                // Each flip is won or lost ("whenever you win a coin flip").
                for won in up {
                    triggers::fire(
                        s,
                        crate::event::GameEvent::CoinsFlipped {
                            player: flipper,
                            count: 1,
                            won: Some(won),
                        },
                    );
                }
            } else {
                s.log(msg!("log-coins-flipped", count = count, heads = heads));
                triggers::fire(
                    s,
                    crate::event::GameEvent::CoinsFlipped {
                        player: flipper,
                        count,
                        won: None,
                    },
                );
            }
        }
        // Rule 705.2: flip after flip, each called (heads, 705.1) and won or
        // lost, until one is lost; `LastCount` the flips won.
        Effect::FlipCoinsUntilLost { player, at_most } => {
            let Some(p) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            // The flips won before this one, when each waits for its player
            // to say which of two coins counts.
            let mut won = std::mem::take(&mut ctx.flips_won) as i32;
            let at_most = at_most.as_ref().map(|n| amount(s, ctx, n));
            while at_most.is_none_or(|n| won < n) {
                // Rule 705.3: an effect may say the flip is won.
                let fixed = coins_come_up_heads(s, p);
                let Some(up) = flip_coins(s, ctx, queue, &[(p, None)], effect, true) else {
                    ctx.flips_won = won as u32;
                    return Progress::Continue;
                };
                let win = up[0];
                triggers::fire(
                    s,
                    crate::event::GameEvent::CoinsFlipped {
                        player: p,
                        count: 1,
                        won: Some(win),
                    },
                );
                s.log(if win {
                    msg!("log-wins-flip", player = s.player_arg(p))
                } else {
                    msg!("log-loses-flip", player = s.player_arg(p))
                });
                if !win {
                    break;
                }
                won += 1;
                // Rule 104.4b: every flip will be won, so the mandatory
                // flipping repeats with no way to stop: the game is a draw.
                if at_most.is_none() && fixed && coins_come_up_heads(s, p) {
                    crate::engine::sba::draw_game(s);
                    return Progress::Continue;
                }
            }
            ctx.last_count = Some(won);
        }
        // Rule 705.2: one coin per object, heads or tails only; the tails
        // ones are "each [object] whose coin comes up tails" (608.2c).
        Effect::FlipCoinForEach(what) => {
            let ids = object_ids(s, ctx, what);
            let coins: Vec<_> = ids.iter().map(|id| (ctx.controller, Some(*id))).collect();
            let Some(up) = flip_coins(s, ctx, queue, &coins, effect, false) else {
                return Progress::Continue;
            };
            let tails: Vec<ObjectId> = ids
                .iter()
                .zip(up)
                .filter(|(_, up)| !up)
                .map(|(id, _)| *id)
                .collect();
            let count = ids.len() as u32;
            if count > 0 {
                s.log(msg!(
                    "log-coins-flipped",
                    count = count,
                    heads = count - tails.len() as u32
                ));
                triggers::fire(
                    s,
                    crate::event::GameEvent::CoinsFlipped {
                        player: ctx.controller,
                        count,
                        won: None,
                    },
                );
            }
            ctx.last_count = Some(tails.len() as i32);
            ctx.tracked = tails;
        }
        // Rule 705.2: a coin each, heads or tails only; "each player whose
        // coin comes up tails" for what follows (608.2c).
        Effect::EachFlipsCoin { players: who } => {
            let mut flipping: Vec<PlayerId> = vec![];
            for p in who.iter().flat_map(|w| players(s, ctx, *w)) {
                if !flipping.contains(&p) {
                    flipping.push(p);
                }
            }
            let coins: Vec<_> = flipping.iter().map(|p| (*p, None)).collect();
            let Some(up) = flip_coins(s, ctx, queue, &coins, effect, false) else {
                return Progress::Continue;
            };
            ctx.coin_tails.clear();
            for (p, heads) in flipping.into_iter().zip(up) {
                if !heads {
                    ctx.coin_tails.push(p);
                }
                s.log(if heads {
                    msg!("log-flips-heads", player = s.player_arg(p))
                } else {
                    msg!("log-flips-tails", player = s.player_arg(p))
                });
                triggers::fire(
                    s,
                    crate::event::GameEvent::CoinsFlipped {
                        player: p,
                        count: 1,
                        won: None,
                    },
                );
            }
            ctx.last_count = Some(ctx.coin_tails.len() as i32);
        }
        // Rule 705.2: the flipper calls (heads, which doesn't change the
        // odds, 705.1) and wins if the coin comes up that way.
        Effect::FlipCoin { player, won, lost } => {
            let Some(p) = players(s, ctx, *player).first().copied() else {
                return Progress::Continue;
            };
            let Some(up) = flip_coins(s, ctx, queue, &[(p, None)], effect, true) else {
                return Progress::Continue;
            };
            let win = up[0];
            triggers::fire(
                s,
                crate::event::GameEvent::CoinsFlipped {
                    player: p,
                    count: 1,
                    won: Some(win),
                },
            );
            s.log(if win {
                msg!("log-wins-flip", player = s.player_arg(p))
            } else {
                msg!("log-loses-flip", player = s.player_arg(p))
            });
            ctx.last_count = Some(win as i32);
            let then = if win { won } else { lost };
            if let Some(e) = then {
                queue.push_front((**e).clone());
            }
        }
        Effect::KeepCoin { up, .. } => ctx.settled_coins.push(*up),
        other => unreachable!("`super::step` sent {other:?} here"),
    }
    Progress::Continue
}

/// Rule 705: flips `coins`, each with its flipper and the object it's for, if
/// any; whether each came up heads (or, `called`, was won: 705.2). `None`
/// when some are flipped more than once
/// (`StaticAbility::CoinsFlippedTwice`): which one of each counts is settled
/// first, by the flipper where they differ, and then `effect`, which flips
/// them, is performed again.
fn flip_coins(
    s: &mut GameState,
    ctx: &mut ResolutionContext,
    queue: &mut VecDeque<Effect>,
    coins: &[(PlayerId, Option<ObjectId>)],
    effect: &Effect,
    called: bool,
) -> Option<Vec<bool>> {
    if !coins.is_empty() && ctx.settled_coins.len() == coins.len() {
        return Some(std::mem::take(&mut ctx.settled_coins));
    }
    // Rule 705.3: unless an effect says they come up heads and are won.
    let fixed: Vec<bool> = coins
        .iter()
        .map(|(p, _)| coins_come_up_heads(s, *p))
        .collect();
    let times: Vec<usize> = coins
        .iter()
        .zip(&fixed)
        .map(|((p, _), fixed)| if *fixed { 1 } else { times_flipped(s, *p) })
        .collect();
    let mut flips: Vec<Vec<bool>> = vec![];
    for (fixed, times) in fixed.iter().zip(&times) {
        flips.push(
            (0..*times)
                .map(|_| *fixed || s.rng.number(2) == 0)
                .collect(),
        );
    }
    if times.iter().all(|t| *t == 1) {
        return Some(flips.concat());
    }
    // Rule 614.1a: "instead flip two coins and ignore one": all of them are
    // flipped before any is ignored.
    ctx.settled_coins.clear();
    let mut settle = vec![];
    for ((p, about), up) in coins.iter().zip(&flips) {
        if up.len() > 1 {
            let heads = up.iter().filter(|up| **up).count();
            s.log(msg!(
                "log-coins-flipped-to-keep-one",
                player = s.player_arg(*p),
                count = up.len(),
                heads = heads
            ));
            if let Some(id) = about {
                s.log(msg!("log-coins-were-for", object = s.name_arg(*id)));
            }
        }
        let keep = |up| Effect::KeepCoin { up, called };
        settle.push(if up.iter().all(|u| *u == up[0]) {
            keep(up[0])
        } else {
            Effect::ChosenBy {
                chooser: PlayerRef::Specific(*p),
                effect: Box::new(Effect::ChoiceOf(vec![keep(true), keep(false)])),
            }
        });
    }
    queue.push_front(effect.clone());
    for step in settle.into_iter().rev() {
        queue.push_front(step);
    }
    None
}
