//! Foretell (rule 702.143): a keyword that functions while the card is in
//! a player's hand. Any time that player has priority during their turn,
//! they may pay {2} and exile the card face down (702.143a), a special
//! action (702.143b, `GameAction::Foretell`, [`foretell`]); it becomes a
//! foretold card (702.143c, `GameObject::foretold_turn`,
//! `Predicate::Foretold`), which its owner may look at while it remains
//! exiled, and may cast after the current turn has ended by paying its
//! foretell cost rather than its mana cost (extension point
//! `mechanics::cast_permission`, [`cast_permission`], with
//! `AlternativeCost::Foretell`; the cost through
//! `mechanics::alternative_cost`, [`cost`]). Rule 601.3f: a face-down card
//! in exile is cast only by a player who may look at it; the spell has the
//! card's own characteristics.

use crate::ability::{Ability, Cost, KeywordCost, StaticAbility};
use crate::action::{AlternativeCost, Payment};
use crate::card::CardDefinition;
use crate::engine::casting::{self, PaymentPurpose};
use crate::engine::zones;
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;

impl Ability {
    /// Foretell [cost] (rule 702.143a).
    pub fn foretell(cost: &str) -> Ability {
        Ability::Foretell(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad foretell cost"),
        ))
    }
}

/// Rules 702.143a / 118.7a: what foretelling costs `player` ({2} less the
/// reductions of their `StaticAbility::Foretelling`s), and whether they may
/// foretell on any player's turn.
pub fn foretelling_terms(s: &GameState, player: PlayerId) -> (ManaCost, bool) {
    let (mut less, mut any_turn, mut free) = (0, false, false);
    // Rule 702.143c: only cards foretold as the special action count.
    let first = || {
        !s.history.this_turn.any(
            crate::event::EventKind::Foretold,
            |e| matches!(e, crate::event::GameEvent::Foretold { player: p, .. } if *p == player),
        )
    };
    for src in s.static_sources() {
        if src.controller != player {
            continue;
        }
        for st in s.active_statics(src) {
            if let StaticAbility::Foretelling {
                costs_less,
                any_turn: any,
                first_free,
            } = st
            {
                less += costs_less;
                any_turn |= any;
                free |= first_free && first();
            }
        }
    }
    let mut cost = ManaCost::parse(if free { "{0}" } else { "{2}" }).expect("valid cost");
    casting::reduce_generic(&mut cost, less);
    (cost, any_turn)
}

/// Rules 702.143a-b / 702.143d: whether `player` may foretell `card` now,
/// costs aside: it's in their hand, it has foretell (its own or granted),
/// and it's their turn (or a `StaticAbility::Foretelling` lets them on any
/// turn). Gives its foretell cost and what foretelling costs. `foretell`
/// checks this first; the client queries ask it (`cast_info`'s
/// `foretell`).
pub(crate) fn may_foretell(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
) -> Result<(KeywordCost, ManaCost), InvalidAction> {
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    if obj.zone != Zone::Hand(player) {
        return Err(InvalidAction::WrongZone { object: card });
    }
    // Rules 702.143a / 702.143d: its foretell cost, granted ones included.
    let keyword_cost = s.ability_list(card).iter().find_map(|a| match a {
        Ability::Foretell(cost) => Some(cost.clone()),
        _ => None,
    });
    let Some(keyword_cost) = keyword_cost else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-foretell",
                card = crate::i18n::Arg::name(&obj.card.name)
            ),
        });
    };
    let (action_cost, any_turn) = foretelling_terms(s, player);
    if s.turn.active_player != player && !any_turn {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-foretell-turn"),
        });
    }
    Ok((keyword_cost, action_cost))
}

/// Rules 702.143a-b: `player` foretells `card` from their hand, a special
/// action any time they have priority during their turn: pay {2} and exile
/// it face down.
pub(crate) fn foretell(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    let (keyword_cost, action_cost) = may_foretell(s, player, card)?;
    if !payment.additional.is_empty() || payment.alternative.is_some() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-foretell-only-cost"),
        });
    }
    casting::pay_special_action_mana(
        s,
        player,
        &action_cost,
        0,
        payment,
        // Rule 106.6: mana restricted to foretelling may pay it.
        PaymentPurpose::SpecialAction(crate::mana::SpecialActionKind::Foretell),
        Some(card),
    )?;
    let turn = s.turn.number;
    let exiled = zones::exile_face_down(s, card).expect("card exists");
    if let Some(o) = s.object_mut(exiled) {
        o.foretold_turn = Some(turn);
        // Rule 702.143e: it keeps the foretell cost it had.
        o.foretell_cost = Some(keyword_cost);
    }
    s.log(msg!("log-foretells", player = s.player_arg(player)));
    crate::engine::triggers::fire(
        s,
        crate::event::GameEvent::Foretold {
            player,
            card: exiled,
        },
    );
    Ok(())
}

/// Rule 702.143d: "[this card] becomes foretold", by an effect
/// (`Effect::BecomeForetold`): it's a foretold card if it's in exile (its
/// owner may look at it, `GameState::visible_to`), castable once this turn
/// has ended for any foretell cost it has there ([`costs`]). It
/// wasn't foretold by a player (702.143c), so nothing triggers.
pub(crate) fn become_foretold(s: &mut GameState, card: ObjectId) {
    let turn = s.turn.number;
    let Some(o) = s.object_mut(card).filter(|o| o.zone == Zone::Exile) else {
        return;
    };
    o.foretold_turn = Some(turn);
    let name = s.name_arg(card);
    s.log(msg!("log-becomes-foretold", card = name));
}

/// Rule 702.143a: its owner may cast a foretold card after the turn it was
/// foretold, for its foretell cost.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    if payment.alternative != Some(AlternativeCost::Foretell) {
        return Ok(None);
    }
    let foretold = card.zone == Zone::Exile
        && card.owner == player
        && card.foretold_turn.is_some_and(|t| t < s.turn.number);
    if !foretold {
        return Err(InvalidAction::WrongZone { object: card.id });
    }
    Ok(Some(CastPermission::new(false)))
}

/// Rules 702.143a / 702.143d-e: each foretell cost the foretold `card` may be
/// cast for: the one it had as it was foretold or an effect gave it, then
/// its own others, judged for `def`, the face cast. A payment's
/// `alternative_instance` counts them (118.9a).
pub(crate) fn costs(s: &GameState, card: ObjectId, def: &CardDefinition) -> Vec<ManaCost> {
    let kept = s.object(card).and_then(|o| o.foretell_cost.clone());
    let own = def.abilities.iter().filter_map(|a| match a {
        Ability::Foretell(cost) if kept.as_ref() != Some(cost) => Some(cost),
        _ => None,
    });
    kept.iter()
        .chain(own)
        .filter_map(|c| c.for_card(def))
        .collect()
}

/// Rule 702.143a: the foretell cost (the `instance`-th of [`costs`])
/// replaces the mana cost (118.9a).
pub(crate) fn cost(
    s: &GameState,
    card: ObjectId,
    def: &CardDefinition,
    instance: Option<usize>,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    costs(s, card, def)
        .into_iter()
        .nth(instance.unwrap_or(0))
        .map(|c| (c, vec![]))
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-foretell-cost",
                card = crate::i18n::Arg::name(&def.name)
            ),
        })
}
