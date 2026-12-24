//! Starting the game (rule 103), including the London mulligan (103.5).
//!
//! Rules implemented: 103.5: each player draws seven, then in turn order
//! starting with the starting player declares keep or mulligan; players who
//! mulligan shuffle their hands back and draw seven again, and repeat; a
//! player who keeps after N mulligans puts N cards on the bottom of their
//! library. 103.8: the starting player then takes the first turn.

use crate::engine::{turn, zones};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{Decision, GameState, GameStatus};
use crate::turn::Step;
use crate::zone::Zone;

const OPENING_HAND: usize = 7;

pub(crate) fn begin(s: &mut GameState, mulligans: bool) {
    let players: Vec<PlayerId> = s.players.iter().map(|p| p.id).collect();
    for p in &players {
        if !mulligans {
            s.player_mut(*p).kept_hand = true;
        }
        // Rule 103.5: draw opening hands.
        for _ in 0..OPENING_HAND {
            zones::draw_card(s, *p, &[]);
        }
    }
    s.status = GameStatus::Mulligans;
    next_decision(s);
}

/// Rule 103.5: players decide in turn order; those who mulligan redraw
/// together, then decide again. Rule 101.4e: the starting player counts as
/// the active player for this APNAP order.
fn next_decision(s: &mut GameState) {
    for p in s.apnap_order() {
        let decided = s.mulligan.decided.iter().any(|(q, _)| *q == p);
        if !s.player(p).kept_hand && !decided {
            s.pending = Some(Decision::Mulligan { player: p });
            return;
        }
    }
    let mulliganed: Vec<PlayerId> = s
        .mulligan
        .decided
        .iter()
        .filter(|(_, m)| *m)
        .map(|(p, _)| *p)
        .collect();
    s.mulligan.decided.clear();
    for p in mulliganed {
        let hand = std::mem::take(&mut s.player_mut(p).hand);
        for id in hand {
            zones::move_object(s, id, Zone::Library(p));
        }
        zones::shuffle_library(s, p);
        s.player_mut(p).mulligans_taken += 1;
        s.log(msg!("log-mulligans", player = s.player_arg(p)));
        for _ in 0..OPENING_HAND {
            zones::draw_card(s, p, &[]);
        }
    }
    if s.players.iter().all(|p| p.kept_hand) {
        opening_hand_actions(s);
    } else {
        next_decision(s);
    }
}

/// Rule 103.6: once mulligans are done, each player in turn order may take
/// actions with cards in their opening hand ("you may begin the game with
/// it on the battlefield", 103.6a).
fn opening_hand_actions(s: &mut GameState) {
    for p in s.apnap_order() {
        if s.mulligan.opening_actions_done.contains(&p) {
            continue;
        }
        let candidates: Vec<ObjectId> = s
            .player(p)
            .hand
            .iter()
            .copied()
            .filter(|id| opening_hand_action(s, p, *id).is_some())
            .collect();
        if candidates.is_empty() {
            s.mulligan.opening_actions_done.push(p);
            continue;
        }
        s.pending = Some(Decision::OpeningHand {
            player: p,
            candidates,
            exiling_for: vec![],
        });
        return;
    }
    start_game(s);
}

/// Rules 103.6a-b: the opening-hand action `card` in `player`'s opening
/// hand allows now, if any: beginning the game on the battlefield ("if
/// you're not the starting player": the active player before the first
/// turn is the starting player, 103.1) or revealing it.
fn opening_hand_action(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
) -> Option<crate::ability::StaticAbility> {
    use crate::ability::{Ability, StaticAbility};
    s.object(card)?.card.abilities.iter().find_map(|a| match a {
        Ability::Static(
            st @ StaticAbility::MayBeginGameOnBattlefield {
                not_starting_player,
                ..
            },
        ) if !(*not_starting_player && s.turn.active_player == player) => Some(st.clone()),
        Ability::Static(st @ StaticAbility::MayRevealFromOpeningHand { .. }) => Some(st.clone()),
        _ => None,
    })
}

/// Rule 103.6a: the chosen cards begin the game on the battlefield (or,
/// 103.6b, are revealed).
pub(crate) fn opening_hand(
    s: &mut GameState,
    player: PlayerId,
    candidates: Vec<ObjectId>,
    objects: Vec<ObjectId>,
) -> Result<(), InvalidAction> {
    for (i, id) in objects.iter().enumerate() {
        if objects[..i].contains(id) || !candidates.contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-begin-on-battlefield", object = id.to_string()),
            });
        }
    }
    s.pending = None;
    let mut exiling_for = vec![];
    for id in objects {
        match opening_hand_action(s, player, id) {
            // Rule 103.6b: a card revealed from the opening hand stays
            // there; what revealing it does is a delayed triggered ability
            // (603.7).
            Some(crate::ability::StaticAbility::MayRevealFromOpeningHand { effect, at }) => {
                s.log(msg!(
                    "log-reveals-from-opening-hand",
                    player = s.player_arg(player),
                    card = s.name_arg(id)
                ));
                crate::visibility::show(s, &[id], None, crate::visibility::RevealEnds::Effect);
                let source_name = s.name_of(id);
                s.delayed_triggers.push(crate::state::DelayedTrigger {
                    outer_roles: Default::default(),
                    source_found: None,
                    key: None,
                    origin: s.resolving_origin(),
                    source_transformations: None,
                    controller: player,
                    source: id,
                    source_name,
                    at,
                    targets: vec![],
                    effect: *effect,
                    this_turn: false,
                    x: 0,
                    target_specs: vec![],
                    created_turn: s.turn.number,
                });
            }
            Some(crate::ability::StaticAbility::MayBeginGameOnBattlefield {
                counters,
                exile_from_hand,
                ..
            }) => {
                s.log(msg!(
                    "log-begins-with-on-battlefield",
                    player = s.player_arg(player),
                    card = s.name_arg(id)
                ));
                let Some(permanent) = zones::move_to_battlefield(s, id, player, false) else {
                    continue;
                };
                // Rule 103.6a: "with [counters] on it".
                for (counter, n) in counters {
                    crate::engine::resolve::put_counters(s, permanent, &counter, n, player);
                }
                if exile_from_hand > 0 {
                    exiling_for.push((permanent, exile_from_hand));
                }
            }
            _ => {}
        }
    }
    // Rule 103.6a: "if you do, exile a card from your hand".
    let hand = s.player(player).hand.clone();
    if !exiling_for.is_empty() && !hand.is_empty() {
        s.pending = Some(Decision::OpeningHand {
            player,
            candidates: hand,
            exiling_for,
        });
        return Ok(());
    }
    s.mulligan.opening_actions_done.push(player);
    opening_hand_actions(s);
    Ok(())
}

/// Rule 103.6a: "if you do, exile [N] card(s) from your hand", for the
/// cards in `exiling_for` that began the game on the battlefield: exactly
/// that many of the cards in hand (all of them, if fewer).
pub(crate) fn opening_hand_exile(
    s: &mut GameState,
    player: PlayerId,
    candidates: Vec<ObjectId>,
    exiling_for: Vec<(ObjectId, u32)>,
    objects: Vec<ObjectId>,
) -> Result<(), InvalidAction> {
    let asked: usize = exiling_for.iter().map(|(_, n)| *n as usize).sum();
    let count = asked.min(candidates.len());
    turn::check_cards_in_hand(s, player, count, &objects)?;
    s.pending = None;
    for id in objects {
        zones::move_object(s, id, Zone::Exile);
    }
    s.mulligan.opening_actions_done.push(player);
    opening_hand_actions(s);
    Ok(())
}

pub(crate) fn keep(s: &mut GameState, player: PlayerId) -> Result<(), InvalidAction> {
    s.player_mut(player).kept_hand = true;
    s.mulligan.decided.push((player, false));
    s.pending = None;
    s.log(msg!("log-keeps", player = s.player_arg(player)));
    let taken = s.player(player).mulligans_taken as usize;
    if taken > 0 {
        let count = taken.min(s.player(player).hand.len());
        s.pending = Some(Decision::PutOnBottom { player, count });
    } else {
        next_decision(s);
    }
    Ok(())
}

/// Rule 103.5: until their opening hand would be zero cards.
pub(crate) fn may_mulligan(s: &GameState, player: PlayerId) -> bool {
    (s.player(player).mulligans_taken as usize) < OPENING_HAND
}

/// Rule 103.5b: the cards in `player`'s hand that say what they may do any
/// time they could mulligan.
pub(crate) fn instead_of_deciding(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    use crate::ability::{Ability, StaticAbility};
    if !may_mulligan(s, player) {
        return vec![];
    }
    let may = Ability::Static(StaticAbility::MayExileHandWhenDecidingToMulligan);
    s.player(player)
        .hand
        .iter()
        .copied()
        .filter(|id| {
            s.object(*id)
                .is_some_and(|o| o.card.abilities.contains(&may))
        })
        .collect()
}

/// Rule 103.5b: `player` exiles their hand and draws that many cards, as a
/// card in it says, and then decides again whether to mulligan.
pub(crate) fn exile_hand_and_draw(
    s: &mut GameState,
    player: PlayerId,
    objects: Vec<ObjectId>,
) -> Result<(), InvalidAction> {
    let allowed = instead_of_deciding(s, player);
    let [card] = objects.as_slice() else {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-not-a-mulligan-choice"),
        });
    };
    if !allowed.contains(card) {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-not-a-mulligan-choice"),
        });
    }
    s.pending = None;
    s.log(msg!(
        "log-exiles-opening-hand",
        player = s.player_arg(player),
        card = s.name_arg(*card)
    ));
    let hand = s.player(player).hand.clone();
    for id in &hand {
        zones::move_object(s, *id, Zone::Exile);
    }
    for _ in 0..hand.len() {
        zones::draw_card(s, player, &[]);
    }
    next_decision(s);
    Ok(())
}

pub(crate) fn mulligan(s: &mut GameState, player: PlayerId) -> Result<(), InvalidAction> {
    // Rule 103.5: "A player can take mulligans until their opening hand
    // would be zero cards, after which they may not take further
    // mulligans."
    if !may_mulligan(s, player) {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-no-more-mulligans"),
        });
    }
    s.mulligan.decided.push((player, true));
    s.pending = None;
    next_decision(s);
    Ok(())
}

pub(crate) fn put_on_bottom(
    s: &mut GameState,
    player: PlayerId,
    count: usize,
    objects: Vec<ObjectId>,
) -> Result<(), InvalidAction> {
    turn::check_cards_in_hand(s, player, count, &objects)?;
    for id in objects {
        zones::move_to_library_bottom(s, id);
    }
    s.pending = None;
    next_decision(s);
    Ok(())
}

fn start_game(s: &mut GameState) {
    s.status = GameStatus::InProgress;
    s.turn.number = 1;
    // Rule 500.1: the starting player takes the first turn.
    let first = s.turn.active_player;
    s.player_mut(first).turns_taken = 1;
    // Rule 728.4: a restarting effect finishes resolving now.
    crate::engine::resolve::finish_restart(s);
    // The opening hands were drawn before any turn (rule 103.5).
    crate::engine::history::begin_turn(s, None);
    crate::engine::history::turn_began(s);
    crate::engine::history::hands_as_turn_begins(s);
    s.mulligan = Default::default();
    s.log(msg!("log-game-begins"));
    turn::controlled_since_turn_began(s);
    turn::enter_step(s, Step::Untap);
}
