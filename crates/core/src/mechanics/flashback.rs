//! Flashback (rule 702.34): "Flashback [cost]" means "You may cast this card
//! from your graveyard if the resulting spell is an instant or sorcery
//! spell by paying [cost] rather than paying its mana cost" and "If the
//! flashback cost was paid, exile this card instead of putting it anywhere
//! else any time it would leave the stack."
//!
//! - Casting from the graveyard: extension point `mechanics::cast_permission`
//!   ([`cast_permission`]), chosen with `AlternativeCost::Flashback`.
//! - The flashback cost replaces the mana cost (118.9a): extension point
//!   `mechanics::alternative_cost` ([`cost`]); the part that isn't mana is
//!   `Ability::FlashbackAdditionalCost`, paid with the spell's other
//!   additional costs.
//! - Granted flashback (a static ability giving cards in a graveyard
//!   flashback, 613.1f; `StaticAbility::GrantAbility`): the card's current
//!   abilities count, and "the flashback cost is equal to its mana cost" is
//!   `KeywordCost::ItsManaCost`.
//! - Several flashback abilities (its own and one granted to it): the
//!   caster names which one's cost is paid (118.9a, [`instances`]).
//! - Exiled as it leaves the stack: the stack entry's `flashback` flag,
//!   read by `resolve::leave_stack` (400.7g: also for granted flashback).

use crate::ability::{Ability, Cost, KeywordCost, StaticAbility};
use crate::action::{AlternativeCost, Payment};
use crate::card::{CardDefinition, CardType};
use crate::effect::Condition;
use crate::error::InvalidAction;
use crate::ids::PlayerId;
use crate::mana::ManaCost;
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::target::ObjectFilter;

impl Ability {
    /// Flashback [cost] (rule 702.34a).
    pub fn flashback(cost: &str) -> Ability {
        Ability::Flashback(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad flashback cost"),
        ))
    }

    /// "[Cards] have flashback. The flashback cost is equal to [its] mana
    /// cost" (rule 702.34a, as a granted ability).
    pub fn flashback_equal_to_mana_cost() -> Ability {
        Ability::Flashback(KeywordCost::ItsManaCost)
    }

    /// "As long as [condition] and this card is in your graveyard, it has
    /// flashback [cost]" (rules 702.34a, 611.3a): a static ability of the
    /// card that works from its graveyard (113.6b), giving the card itself
    /// flashback while the condition holds, judged for its owner with the
    /// card as the source (`layers`: a card's own grants to itself outside
    /// the battlefield).
    pub fn flashback_as_long_as(condition: Condition, cost: &str) -> Ability {
        Ability::Static(StaticAbility::Conditional {
            condition,
            ability: Box::new(StaticAbility::GrantAbility {
                filter: ObjectFilter::card_in_graveyard().this(),
                ability: Box::new(Ability::flashback(cost)),
            }),
        })
    }
}

/// Rule 702.34a: flashback lets the card be cast from its owner's
/// graveyard, and only from there.
pub(crate) fn cast_permission(
    s: &crate::state::GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    if payment.alternative != Some(AlternativeCost::Flashback) {
        return Ok(None);
    }
    if !s.in_graveyard_to_play_from(player, card.zone) {
        return Err(InvalidAction::WrongZone { object: card.id });
    }
    // "If the resulting spell is an instant or sorcery spell".
    if !(card.card.has_type(CardType::Instant) || card.card.has_type(CardType::Sorcery)) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-flashback-instant-sorcery"),
        });
    }
    Ok(Some(CastPermission::new(false)))
}

/// The flashback abilities among `abilities`, the card's current ones
/// (613.1f: granted ones too), in order (118.9a: the payment's
/// `alternative_instance` counts them), each with the rest of its cost. That
/// (`Ability::FlashbackAdditionalCost`) is of the card's own, the first.
pub(crate) fn instances<'a>(
    abilities: &'a [Ability],
    def: &CardDefinition,
) -> Vec<(&'a KeywordCost, Vec<Cost>)> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Flashback(cost) => Some(cost),
            _ => None,
        })
        .enumerate()
        .map(|(i, cost)| {
            let rest = def.abilities.iter().filter_map(|a| match a {
                Ability::FlashbackAdditionalCost(c) if i == 0 => Some(c.clone()),
                _ => None,
            });
            (cost, rest.collect())
        })
        .collect()
}

/// Rule 702.34a: flashback's cost replaces the mana cost (118.9a), and the
/// rest of the flashback cost is paid with it.
pub(crate) fn cost(
    abilities: &[Ability],
    def: &CardDefinition,
    instance: Option<usize>,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    let (cost, other) = instances(abilities, def)
        .into_iter()
        .nth(instance.unwrap_or(0))
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-flashback",
                card = crate::i18n::Arg::name(&def.name)
            ),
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
    Ok((mana, other))
}
