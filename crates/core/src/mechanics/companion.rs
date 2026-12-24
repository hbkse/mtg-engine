//! Companion (rule 702.139): "Companion—[Condition]" is a keyword ability
//! that functions outside the game (702.139a). Before the game begins, a
//! player may reveal one card with companion from outside the game (their
//! sideboard) if their starting deck meets its condition (103.2b;
//! 702.139b: the deck once the sideboard is set aside); once per game,
//! any time they could cast a sorcery, they may pay {3} to put it into
//! their hand (116.2g, a special action). Once there it stays in the game
//! (702.139c).
//!
//! - The keyword is `Ability::Companion(CompanionCondition)`; the
//!   conditions are written over the starting deck's cards
//!   ([`CompanionCondition`]).
//! - The reveal is `PlayerConfig::with_companion` (the sideboard card), checked
//!   by `GameState::new` ([`check`]) and kept on `Player::companion`.
//! - The special action is `GameAction::PutCompanionIntoHand`
//!   ([`put_into_hand`]); `queries::companion_option` offers it.

use crate::ability::Ability;
use crate::action::Payment;
use crate::card::CardDefinition;
use crate::engine::asker::Asker;
use crate::engine::casting::{self, PaymentPurpose};
use crate::error::InvalidAction;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, SpecialActionKind};
use crate::state::{GameState, ResolutionContext};
use crate::target::{ObjectFilter, Together};
use crate::zone::Zone;
use serde::{Deserialize, Serialize};

/// A companion's condition on its owner's starting deck (rules 702.139a-b).
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum CompanionCondition {
    /// "Each [cards] card in your starting deck [matches `must`]" ("each
    /// permanent card ... has mana value 2 or less", "each creature card is
    /// a Cat, Elemental, Nightmare, Dinosaur, or Beast").
    EachCard {
        cards: ObjectFilter,
        must: ObjectFilter,
    },
    /// "Each [cards] card in your starting deck [has a different name /
    /// shares a card type]": the requirement on those cards as a whole.
    Together {
        cards: ObjectFilter,
        together: Together,
    },
    /// "No card in your starting deck has more than one of the same mana
    /// symbol in its mana cost" (the same symbol exactly: {X}{X}, {R/G}{R/G}).
    NoRepeatedManaSymbol,
    /// "Your starting deck contains at least [n] cards more than the
    /// minimum deck size" (rule 100.2a: the format's minimum,
    /// `GameConfig::minimum_deck_size`).
    MoreThanMinimumDeckSize(u32),
}

impl Ability {
    /// "Companion—[condition]" (rule 702.139a).
    pub fn companion(condition: CompanionCondition) -> Ability {
        Ability::Companion(condition)
    }
}

/// The card's companion condition, if it has companion.
pub fn condition(card: &CardDefinition) -> Option<&CompanionCondition> {
    card.abilities.iter().find_map(|a| match a {
        Ability::Companion(c) => Some(c),
        _ => None,
    })
}

/// Rules 103.2b / 702.139a-b: whether `player`'s starting deck (the cards in
/// their library as the game is set up, `deck`) meets `condition`.
pub(crate) fn deck_meets(
    s: &GameState,
    player: PlayerId,
    deck: &[ObjectId],
    condition: &CompanionCondition,
    minimum_deck_size: u32,
) -> bool {
    let of = |filter: &ObjectFilter| -> Vec<ObjectId> {
        deck.iter()
            .copied()
            .filter(|id| {
                crate::engine::targets::object_matches(s, filter, *id, Asker::new(player, None))
            })
            .collect()
    };
    match condition {
        CompanionCondition::EachCard { cards, must } => of(cards).into_iter().all(|id| {
            crate::engine::targets::object_matches(s, must, id, Asker::new(player, None))
        }),
        CompanionCondition::Together { cards, together } => {
            let ids = of(cards);
            let ctx = ResolutionContext::new(player, ObjectId::NONE);
            crate::engine::targets::together_holds(s, together, &ids, &ctx)
        }
        CompanionCondition::NoRepeatedManaSymbol => deck.iter().all(|id| {
            s.object(*id)
                .and_then(|o| o.card.mana_cost.clone())
                .is_none_or(|cost| {
                    cost.symbols
                        .iter()
                        .enumerate()
                        .all(|(i, sym)| !cost.symbols[..i].contains(sym))
                })
        }),
        CompanionCondition::MoreThanMinimumDeckSize(n) => {
            deck.len() as u32 >= minimum_deck_size + n
        }
    }
}

/// Rules 116.2g / 702.139a: `player` pays {3} and puts their revealed
/// companion from outside the game into their hand, any time they could
/// cast a sorcery, once per game.
pub(crate) fn put_into_hand(
    s: &mut GameState,
    player: PlayerId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    let Some(index) = companion_index(s, player) else {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-no-companion"),
        });
    };
    if !casting::sorcery_timing_ok(s, player) {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-companion-timing"),
        });
    }
    if !payment.additional.is_empty() || payment.alternative.is_some() {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-companion-only-cost"),
        });
    }
    casting::pay_special_action_mana(
        s,
        player,
        &cost(),
        0,
        payment,
        // Rule 106.6: mana restricted to special actions may pay it.
        PaymentPurpose::SpecialAction(SpecialActionKind::Companion),
        None,
    )?;
    let card = s.player_mut(player).sideboard.remove(index);
    // Rule 702.139c: it stays in the game from now on.
    s.player_mut(player).companion = None;
    s.log(msg!(
        "log-puts-companion-into-hand",
        player = s.player_arg(player),
        card = Arg::name(card.name.clone())
    ));
    let id = s.new_object(card, player, Zone::Hand(player));
    s.player_mut(player).hand.push(id);
    Ok(())
}

/// Rule 116.2g: {3}.
pub fn cost() -> ManaCost {
    ManaCost::parse("{3}").expect("valid cost")
}

/// Where `player`'s revealed companion is in their sideboard, while it's
/// still outside the game.
pub fn companion_index(s: &GameState, player: PlayerId) -> Option<usize> {
    let p = s.player(player);
    let revealed = p.companion.as_ref()?;
    p.sideboard
        .iter()
        .position(|c| c.oracle_id.as_ref() == Some(revealed))
}
