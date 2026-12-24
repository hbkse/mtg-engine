//! Values of the game log's messages (`GameState::log`, `i18n/en/log.ftl`).
//!
//! A log entry is a [`Message`] kept in the state and rendered when shown,
//! in the reader's language, so every value in it renders then too: card
//! names as [`Arg::Name`], subtypes as [`Arg::Subtype`], and the engine's
//! own words (steps, zones, colors, counters, lists) as nested messages,
//! never as text rendered when the entry was made.

use crate::i18n::{Arg, Message, msg};
use crate::state::GameState;

/// A step or main phase as rules text names it ("upkeep step").
pub(crate) fn step(step: crate::turn::Step) -> Message {
    use crate::turn::Step as S;
    match step {
        S::Untap => msg!("step-untap"),
        S::Upkeep => msg!("step-upkeep"),
        S::Draw => msg!("step-draw"),
        S::PrecombatMain => msg!("step-precombat-main"),
        S::BeginningOfCombat => msg!("step-beginning-of-combat"),
        S::DeclareAttackers => msg!("step-declare-attackers"),
        S::DeclareBlockers => msg!("step-declare-blockers"),
        S::FirstStrikeCombatDamage => msg!("step-first-strike-combat-damage"),
        S::CombatDamage => msg!("step-combat-damage"),
        S::EndOfCombat => msg!("step-end-of-combat"),
        S::PostcombatMain => msg!("step-postcombat-main"),
        S::End => msg!("step-end"),
        S::Cleanup => msg!("step-cleanup"),
    }
}

/// A color ("white").
pub(crate) fn color(color: crate::mana::Color) -> Message {
    use crate::mana::Color as C;
    match color {
        C::White => msg!("color-white"),
        C::Blue => msg!("color-blue"),
        C::Black => msg!("color-black"),
        C::Red => msg!("color-red"),
        C::Green => msg!("color-green"),
    }
}

/// A type of mana ("green", "colorless").
pub(crate) fn mana_type(mana: crate::mana::ManaType) -> Message {
    use crate::mana::ManaType as M;
    match mana {
        M::White => msg!("color-white"),
        M::Blue => msg!("color-blue"),
        M::Black => msg!("color-black"),
        M::Red => msg!("color-red"),
        M::Green => msg!("color-green"),
        M::Colorless => msg!("color-colorless"),
    }
}

/// A word a text-changing effect replaces (rule 612.2).
pub(crate) fn text_word(word: &crate::effect::TextWord) -> Arg {
    use crate::effect::TextWord as W;
    match word {
        W::Color(c) => color(*c).into(),
        W::BasicLandType(t) | W::CreatureType(t) => Arg::subtype(t.clone()),
    }
}

/// A zone ("the battlefield", "Alice's graveyard").
pub(crate) fn zone(state: &GameState, zone: crate::zone::Zone) -> Message {
    use crate::zone::Zone as Z;
    let name = |p: crate::ids::PlayerId| player(state, p);
    match zone {
        Z::Library(p) => msg!("zone-library", player = name(p)),
        Z::Hand(p) => msg!("zone-hand", player = name(p)),
        Z::Graveyard(p) => msg!("zone-graveyard", player = name(p)),
        Z::Battlefield => msg!("zone-battlefield"),
        Z::Stack => msg!("zone-stack"),
        Z::Exile => msg!("zone-exile"),
        Z::Command => msg!("zone-command"),
        Z::PhasedOut => msg!("zone-phased-out"),
        // Rule 400.11: outside the game.
        Z::Outside(_) => msg!("zone-outside"),
    }
}

/// A player, by name (shown as it is, or an engine-given name in the
/// reader's language: `i18n::player_name`).
pub(crate) fn player(state: &GameState, p: crate::ids::PlayerId) -> Arg {
    Arg::PlayerName(
        state
            .players
            .iter()
            .find(|x| x.id == p)
            .map_or_else(|| p.to_string(), |x| x.name.clone()),
    )
}

/// A kind of counter ("+1/+1", "charge").
pub(crate) fn counter(counter: &crate::object::CounterKind) -> Message {
    use crate::object::CounterKind as C;
    match counter {
        C::PlusOnePlusOne => msg!("counter-plus-one"),
        C::MinusOneMinusOne => msg!("counter-minus-one"),
        C::Loyalty => msg!("counter-loyalty"),
        C::Named(name) => {
            let key = crate::queries::describe::named_counter_key(name);
            if crate::i18n::try_message(&key, &[]).is_none() {
                debug_assert!(false, "no message {key:?} for the counter kind {name:?}");
            }
            Message::new(&key, vec![])
        }
    }
}

/// "a +1/+1 counter", "2 charge counters".
pub(crate) fn counters(count: u32, kind: &crate::object::CounterKind) -> Message {
    msg!("counters", count = count, counter = counter(kind))
}

/// Items joined as a list, "a, b and c" (`describe::and_list`, kept to
/// render later).
pub(crate) fn and_list(items: Vec<Arg>) -> Arg {
    list(items, "list-and")
}

/// Items joined as a list, "a, b or c".
#[allow(dead_code)]
pub(crate) fn or_list(items: Vec<Arg>) -> Arg {
    list(items, "list-or")
}

fn list(mut items: Vec<Arg>, last_two: &str) -> Arg {
    let Some(last) = items.pop() else {
        return msg!("list-nothing").into();
    };
    if items.is_empty() {
        return last;
    }
    let first = items
        .into_iter()
        .rev()
        .reduce(|rest, first| msg!("list-sep", first = first, rest = rest).into())
        .expect("at least one item");
    Message::new(last_two, vec![("first", first), ("last", last)]).into()
}
