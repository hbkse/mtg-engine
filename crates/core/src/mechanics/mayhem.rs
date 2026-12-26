//! Mayhem (rule 702.187): a static ability that functions while the card
//! is in a graveyard (702.187a). "Mayhem [cost]" means "As long as you
//! discarded this card this turn, you may cast it from your graveyard by
//! paying [cost] rather than paying its mana cost" (702.187b); "Mayhem"
//! without a cost means "You may play this card from your graveyard if you
//! discarded it this turn" (702.187c).
//!
//! - The keyword is `Ability::Mayhem`; a static ability may grant it to
//!   cards in a graveyard with "the mayhem cost is equal to its mana cost"
//!   (`KeywordCost::ItsManaCost`), so the card's current abilities count.
//! - "You discarded this card this turn": the turn's history has its
//!   `GameEvent::Discarded` (the card is still the object it became, 400.7).
//! - Casting it: extension point `mechanics::cast_permission`
//!   ([`cast_permission`]) with `AlternativeCost::Mayhem`, whose cost
//!   replaces the mana cost (118.9a, extension point
//!   `mechanics::alternative_cost`, [`cost`]); "if this spell's mayhem cost
//!   was paid" is [`Condition::mayhem_cost_paid`]. Without a cost, it's cast
//!   normally, or played as a land (extension point
//!   `mechanics::land_play_permission`, [`land_play_permission`]).

use crate::ability::{Ability, Cost, KeywordCost};
use crate::action::{AlternativeCost, Payment};
use crate::card::CardDefinition;
use crate::effect::{Condition, Objects};
use crate::error::InvalidAction;
use crate::event::GameEvent;
use crate::ids::PlayerId;
use crate::mana::ManaCost;
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;
use crate::target::{FilterZone, ObjectFilter};
use crate::zone::Zone;

impl Ability {
    /// Mayhem [cost] (rule 702.187b).
    pub fn mayhem(cost: &str) -> Ability {
        Ability::Mayhem(Some(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad mayhem cost"),
        )))
    }

    /// "Mayhem" without a cost (rule 702.187c).
    pub fn mayhem_without_cost() -> Ability {
        Ability::Mayhem(None)
    }

    /// "[Cards] have mayhem. The mayhem cost is equal to [its] mana cost"
    /// (rule 702.187b, as a granted ability).
    pub fn mayhem_equal_to_mana_cost() -> Ability {
        Ability::Mayhem(Some(KeywordCost::ItsManaCost))
    }
}

impl Condition {
    /// "If this spell's mayhem cost was paid" (rule 702.187b).
    pub fn mayhem_cost_paid() -> Condition {
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::in_zone(FilterZone::Any)
                .alternative_cost_paid(AlternativeCost::Mayhem),
        }
    }
}

/// The card's mayhem abilities (its current ones, 613.1f): `Some(cost)` for
/// "Mayhem [cost]", `None` for "Mayhem" without one.
fn mayhem_abilities(s: &GameState, card: &GameObject) -> Vec<Option<KeywordCost>> {
    s.ability_list(card.id)
        .iter()
        .filter_map(|a| match a {
            Ability::Mayhem(cost) => Some(cost.clone()),
            _ => None,
        })
        .collect()
}

/// Rule 702.187b: "as long as you discarded this card this turn": it's in
/// `player`'s graveyard, and `player` discarded it this turn.
fn discarded_this_turn(s: &GameState, player: PlayerId, card: &GameObject) -> bool {
    card.zone == Zone::Graveyard(player)
        && s.history.this_turn.any(crate::event::EventKind::Discarded, |e| {
            matches!(e, GameEvent::Discarded { player: p, card: c, .. } if *p == player && *c == card.id)
        })
}

/// Rules 702.187b-c: a card `player` discarded this turn may be cast from
/// their graveyard for its mayhem cost, or, with mayhem without a cost,
/// cast normally.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    let paying_mayhem = payment.alternative == Some(AlternativeCost::Mayhem);
    if !paying_mayhem && !matches!(card.zone, Zone::Graveyard(_)) {
        return Ok(None);
    }
    let abilities = mayhem_abilities(s, card);
    let discarded = discarded_this_turn(s, player, card);
    if paying_mayhem {
        if !abilities.iter().any(Option::is_some) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-no-mayhem",
                    card = crate::i18n::Arg::name(&card.card.name)
                ),
            });
        }
        if !discarded {
            return Err(InvalidAction::WrongZone { object: card.id });
        }
        return Ok(Some(CastPermission::new(false)));
    }
    let costless = discarded && abilities.iter().any(Option::is_none);
    Ok(costless.then_some(CastPermission::new(false)))
}

/// Rule 702.187c: a land card with mayhem without a cost that `player`
/// discarded this turn may be played from their graveyard.
pub(crate) fn land_play_permission(s: &GameState, player: PlayerId, card: &GameObject) -> bool {
    discarded_this_turn(s, player, card) && mayhem_abilities(s, card).iter().any(Option::is_none)
}

/// Rule 702.187b: the mayhem cost replaces the mana cost (118.9a).
pub(crate) fn cost(
    abilities: &[Ability],
    def: &CardDefinition,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    let cost = abilities
        .iter()
        .find_map(|a| match a {
            Ability::Mayhem(Some(cost)) => Some(cost),
            _ => None,
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-mayhem", card = crate::i18n::Arg::name(&def.name)),
        })?;
    // Rule 118.6: "equal to its mana cost" with no mana cost can't be paid.
    let mana = cost
        .for_card(def)
        .ok_or_else(|| InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!(
                "errors-no-mana-cost",
                card = crate::i18n::Arg::name(&def.name)
            ),
        })?;
    Ok((mana, vec![]))
}
