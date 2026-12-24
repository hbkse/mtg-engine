//! Disturb (rule 702.146): "Disturb [cost]" means "You may cast this card
//! transformed from your graveyard by paying [cost] rather than its mana
//! cost" (702.146a); the spell, cast with its back face up, enters the
//! battlefield back face up (702.146b).
//!
//! - The keyword is `Ability::Disturb`, on a transforming card's front face
//!   (`Ability::disturb("{cost}")`).
//! - Cast transformed: with `AlternativeCost::Disturb` in the payment,
//!   `casting::cast_spell` turns the card over first ([`begin_casting`],
//!   `double_faced::cast_transformed`, rules 712.8a / 712.8c: only the
//!   back face is evaluated from then on; 712.6d: its mana value is its
//!   front face's), judging the disturb ability by the front face (712.8d:
//!   the front face's abilities that let it be cast are considered).
//! - From the graveyard only: extension point `mechanics::cast_permission`
//!   ([`cast_permission`]); the cost replaces the mana cost (118.9a,
//!   extension point `mechanics::alternative_cost`, [`cost`]).
//! - 702.146b: it enters back face up, as a resolving spell keeps the face
//!   it had on the stack (712.10).

use crate::ability::{Ability, Cost, KeywordCost};
use crate::action::{AlternativeCost, Payment};
use crate::card::CardDefinition;
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;

impl Ability {
    /// Disturb [cost] (rule 702.146a).
    pub fn disturb(cost: &str) -> Ability {
        Ability::Disturb(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad disturb cost"),
        ))
    }
}

/// The disturb cost printed on the card's front face, if it has one.
fn disturb_cost(card: &CardDefinition) -> Option<&KeywordCost> {
    card.front_face_definition()
        .abilities
        .iter()
        .find_map(|a| match a {
            Ability::Disturb(cost) => Some(cost),
            _ => None,
        })
}

/// Rules 702.146a / 712.8a: casting `card` with its disturb cost turns it
/// over before anything about the spell is checked. A card that isn't a
/// transforming double-faced card front face up with disturb, or isn't in
/// its owner's graveyard, can't be.
pub(crate) fn begin_casting(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    if payment.alternative != Some(AlternativeCost::Disturb) {
        return Ok(());
    }
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    if !s.in_graveyard_to_play_from(player, obj.zone) {
        return Err(InvalidAction::WrongZone { object: card });
    }
    if obj.card.is_back_face() || disturb_cost(&obj.card).is_none() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-disturb",
                card = crate::i18n::Arg::name(&obj.card.name)
            ),
        });
    }
    crate::mechanics::double_faced::cast_transformed(s, card)
}

/// Rule 702.146a: disturb lets the card be cast from its owner's
/// graveyard, and only from there (turned over by [`begin_casting`]).
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    if payment.alternative != Some(AlternativeCost::Disturb) {
        return Ok(None);
    }
    if !s.in_graveyard_to_play_from(player, card.zone) || disturb_cost(&card.card).is_none() {
        return Err(InvalidAction::WrongZone { object: card.id });
    }
    Ok(Some(CastPermission::new(false)))
}

/// Rules 702.146a / 118.9a: the disturb cost replaces the mana cost.
pub(crate) fn cost(def: &CardDefinition) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    let cost = disturb_cost(def).ok_or_else(|| InvalidAction::InvalidChoice {
        reason: crate::i18n::msg!(
            "errors-no-disturb",
            card = crate::i18n::Arg::name(&def.name)
        ),
    })?;
    let mana =
        cost.for_card(def.front_face_definition())
            .ok_or_else(|| InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!(
                    "errors-no-mana-cost",
                    card = crate::i18n::Arg::name(&def.name)
                ),
            })?;
    Ok((mana, vec![]))
}
