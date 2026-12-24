//! Restarting the game (rules 104.6, 728): `Effect::RestartGame`.
//!
//! Rules implemented: 104.1 / 728.1: the game ends at once, with no winner,
//! loser or draw, and its players start a new game following rule 103 (the
//! decks shuffled, opening hands and mulligans, opening-hand actions);
//! 728.1a: the restarting effect's controller is the starting player;
//! 728.2: every card involved in the game when it ended (not tokens or
//! copies, 111.7 / 707.10a; a melded or merged permanent's cards,
//! 713.8, 731.3; a
//! phased-out permanent's) is in the new game, owned as before, in its
//! owner's library, except the cards the effect leaves in exile; 728.4: the
//! effect finishes resolving just before the first turn's untap step (its
//! further instructions are a resolution paused across the pregame
//! procedure, `GameState::paused_resolution`, followed by
//! `mulligan::start_game`), with no player getting priority.
//!
//! The new game is a new `GameState`: nothing of the old one carries over
//! (counters, emblems, effects, life totals, designations, history) but the
//! players, their sideboards and revealed companions (cards can't move
//! between deck and sideboard), the random number generator, object ids and
//! timestamps (kept unique across the restart) and the log.

use crate::card::CardDefinition;
use crate::effect::Effect;
use crate::engine::asker::Asker;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::state::{GameState, Outcome, PausedResolution, ResolutionContext};
use crate::target::ObjectFilter;
use crate::zone::Zone;
use std::sync::Arc;

/// Rule 728: restarts the game `ctx`'s spell or ability is resolving in,
/// leaving in exile the cards `leaving_in_exile` matches; `then` is
/// followed just before the new game's first turn, "those cards"
/// (`Objects::LastMoved`) being the cards left in exile.
pub(crate) fn restart(
    s: &mut GameState,
    ctx: &ResolutionContext,
    leaving_in_exile: &ObjectFilter,
    then: &Effect,
) {
    let controller = ctx.controller;
    let kept: Vec<ObjectId> = s
        .exile
        .iter()
        .copied()
        .filter(|id| {
            crate::engine::targets::object_matches(
                s,
                leaving_in_exile,
                *id,
                Asker::of(ctx).as_player(controller),
            )
        })
        .collect();
    // Rule 728.2: the cards involved in the game, by owner.
    let mut cards: Vec<(PlayerId, Arc<CardDefinition>, bool)> = vec![];
    for (id, o) in &s.objects {
        // Rule 400.11a: a card outside the game isn't involved in it; nor
        // are emblems and the like in the command zone (114.1), only cards.
        if matches!(o.zone, Zone::Outside(_))
            || (o.zone == Zone::Command && !s.card_in_command_zone(*id))
            || o.is_copy
        {
            continue;
        }
        let keep = kept.contains(id);
        let mut its_cards = o.represented_by();
        if its_cards.is_empty() {
            its_cards.push(o.original_card.clone().unwrap_or_else(|| o.card.clone()));
        }
        its_cards.retain(|c| !c.is_token);
        cards.extend(its_cards.into_iter().map(|c| (o.owner, c, keep)));
    }
    let names: Vec<String> = s.players.iter().map(|p| p.name.clone()).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut new = GameState::blank(&names, s.starting_life, 0);
    new.rng = s.rng.clone();
    new.next_object_id = s.next_object_id;
    new.next_timestamp = s.next_timestamp;
    new.log = std::mem::take(&mut s.log);
    // The game's cards are the same ones (rule 728.1).
    new.card_table = s.card_table.clone();
    for (old, p) in s.players.iter().zip(new.players.iter_mut()) {
        p.sideboard = old.sideboard.clone();
        p.companion = old.companion.clone();
    }
    let mut left_in_exile = vec![];
    for (owner, card, keep) in cards {
        if keep {
            let id = new.new_object(card, owner, Zone::Exile);
            new.exile.push(id);
            left_in_exile.push(id);
        } else {
            let id = new.new_object(card, owner, Zone::Library(owner));
            new.player_mut(owner).library.push(id);
        }
    }
    // Rule 103.3: each player shuffles their deck.
    for p in 0..new.players.len() {
        crate::engine::zones::shuffle_library(&mut new, PlayerId(p as u8));
    }
    new.log(msg!("log-game-restarts"));
    // Rule 728.1a.
    new.turn.active_player = controller;
    new.log(msg!("log-first-turn", player = new.player_arg(controller)));
    // Rule 728.4: the rest of the effect waits for the pregame procedure.
    let mut rest = ResolutionContext::new(controller, ctx.source);
    rest.call(Name::KEPT, Outcome::of(left_in_exile.clone()));
    rest.last_moved = left_in_exile;
    new.paused_resolution = Some(PausedResolution {
        ctx: rest,
        remaining: vec![then.clone()],
    });
    new.asking = std::mem::take(&mut s.asking);
    *s = new;
    // Rule 103.5: opening hands and mulligans.
    crate::engine::mulligan::begin(s, true);
}
