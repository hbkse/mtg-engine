//! Beam me up (rule 702.196): "Beam me up [cost]" means "You may cast this
//! card from your graveyard if the resulting spell is an instant or sorcery
//! spell by paying [cost] and returning a creature you control to its
//! owner's hand rather than paying its mana cost" and "If the beam me up
//! cost was paid, exile this card instead of putting it anywhere else any
//! time it would leave the stack" (702.196a).
//!
//! - The keyword is `Ability::BeamMeUp`; a static ability may grant it ("each
//!   card in your graveyard has beam me up. The beam me up cost is equal to
//!   that spell's mana cost", `KeywordCost::ItsManaCost`), so the card's
//!   current abilities count, its own first; with several, the payment's
//!   `alternative_instance` names the one used (118.9a / 601.2b).
//! - Casting it: extension point `mechanics::cast_permission`
//!   ([`cast_permission`]) with `AlternativeCost::BeamMeUp`, from its
//!   owner's graveyard only; its cost replaces the mana cost (118.9a,
//!   extension point `mechanics::alternative_cost`, [`cost`]).
//! - The creature returned: named in the payment (`AdditionalCost::Return`),
//!   checked with the other declared costs (`mechanics::declared_costs`,
//!   [`returnable`]) and returned as the total cost is paid (601.2h). A
//!   creature that "can't be beamed up" (702.196b,
//!   `Restriction::CantBeBeamedUp`) can't be returned, nor one the ability
//!   itself excludes (`Ability::BeamMeUp::cant_return`: "Scotty can't be
//!   beamed up to cast a spell this way", bound to the object that granted
//!   it, 201.5a).
//! - Exiled as it leaves the stack: the stack entry's exile flag, as for
//!   flashback (`resolve::leave_stack`).

use crate::ability::{Ability, KeywordCost};
use crate::action::{AlternativeCost, Payment};
use crate::card::{CardDefinition, CardType};
use crate::engine::asker::Asker;
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;
use crate::target::ObjectFilter;

impl Ability {
    /// Beam me up [cost] (rule 702.196a).
    pub fn beam_me_up(cost: &str) -> Ability {
        Ability::BeamMeUp {
            cost: KeywordCost::Mana(ManaCost::parse(cost).expect("bad beam me up cost")),
            cant_return: None,
            granted_by: None,
        }
    }

    /// "[Cards] have beam me up. The beam me up cost is equal to that
    /// spell's mana cost" (rule 702.196a, as a granted ability; 118.6: a
    /// card with no mana cost can't be cast this way).
    pub fn beam_me_up_equal_to_mana_cost() -> Ability {
        Ability::BeamMeUp {
            cost: KeywordCost::ItsManaCost,
            cant_return: None,
            granted_by: None,
        }
    }

    /// This beam me up ability, except that the permanents `filter`
    /// matches can't be returned to cast a spell with it (rule 702.196b,
    /// "[this] can't be beamed up to cast a spell this way":
    /// `ObjectFilter::permanent().granting_source()`, the granting object).
    pub fn except_beaming_up(self, filter: ObjectFilter) -> Ability {
        match self {
            Ability::BeamMeUp {
                cost, granted_by, ..
            } => Ability::BeamMeUp {
                cost,
                cant_return: Some(filter),
                granted_by,
            },
            other => panic!("except_beaming_up on a non-beam-me-up ability: {other:?}"),
        }
    }
}

/// The beam me up abilities among `abilities`, in order (rule 118.9a: the
/// payment's `alternative_instance` counts them): each one's cost and the
/// permanents it can't return, bound to its granter (201.5a).
pub(crate) fn instances(abilities: &[Ability]) -> Vec<(&KeywordCost, Option<ObjectFilter>)> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::BeamMeUp {
                cost,
                cant_return,
                granted_by,
            } => Some((
                cost,
                cant_return
                    .as_ref()
                    .map(|f| f.bound_to_granter(*granted_by)),
            )),
            _ => None,
        })
        .collect()
}

/// Rule 702.196a: beam me up lets the card be cast from its owner's
/// graveyard, and only from there, if the resulting spell is an instant or
/// sorcery spell.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Result<Option<CastPermission>, InvalidAction> {
    if payment.alternative != Some(AlternativeCost::BeamMeUp) {
        return Ok(None);
    }
    if !s.in_graveyard_to_play_from(player, card.zone) {
        return Err(InvalidAction::WrongZone { object: card.id });
    }
    let has = s
        .abilities_as_cast(card.id, player)
        .iter()
        .any(|a| matches!(a, Ability::BeamMeUp { .. }));
    if !has {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-beam-me-up",
                card = crate::i18n::Arg::name(&card.card.name)
            ),
        });
    }
    // "If the resulting spell is an instant or sorcery spell".
    if !(card.card.has_type(CardType::Instant) || card.card.has_type(CardType::Sorcery)) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-beam-me-up-instant-sorcery"),
        });
    }
    Ok(Some(CastPermission::new(false)))
}

/// Rule 702.196a: the beam me up cost (the `instance`-th) replaces the mana
/// cost (118.9a); the creature it returns is checked with the declared
/// costs.
pub(crate) fn cost(
    abilities: &[Ability],
    def: &CardDefinition,
    instance: Option<usize>,
) -> Result<ManaCost, InvalidAction> {
    let all = instances(abilities);
    let (cost, _) = all
        .get(instance.unwrap_or(0))
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-beam-me-up",
                card = crate::i18n::Arg::name(&def.name)
            ),
        })?;
    // Rule 118.6: "equal to its mana cost" with no mana cost can't be paid.
    cost.for_card(def)
        .ok_or_else(|| InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!(
                "errors-no-mana-cost",
                card = crate::i18n::Arg::name(&def.name)
            ),
        })
}

/// Rules 702.196a-b: whether `player` may return `id` to its owner's hand
/// to pay the `instance`-th beam me up cost among `abilities` (those of
/// `card`, the card being cast): a creature they control that can be
/// beamed up, and not one that ability excludes.
pub(crate) fn returnable(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    abilities: &[Ability],
    instance: Option<usize>,
    id: ObjectId,
) -> bool {
    let creature = s
        .object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.controller == player)
        && s.is_creature(id);
    if !creature
        || s.restricted(id, |r| {
            matches!(r, crate::ability::Restriction::CantBeBeamedUp)
        })
    {
        return false;
    }
    match instances(abilities).get(instance.unwrap_or(0)) {
        Some((_, Some(excluded))) => {
            !crate::engine::targets::object_matches(s, excluded, id, Asker::new(player, Some(card)))
        }
        Some((_, None)) => true,
        None => false,
    }
}

/// For clients: the creatures `player` could return to cast `card` with
/// its `instance`-th beam me up ability (rules 702.196a-b).
pub fn return_candidates(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
    instance: Option<usize>,
) -> Vec<ObjectId> {
    let abilities = s.abilities_as_cast(card, player);
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| returnable(s, player, card, &abilities, instance, *id))
        .collect()
}
