//! Jump-start (rules 702.133, 702.133a): `Keyword::JumpStart`, two static
//! abilities: "You may cast this card from your graveyard if the resulting
//! spell is an instant or sorcery spell by discarding a card as an
//! additional cost to cast it" and "If this spell was cast using its
//! jump-start ability, exile this card instead of putting it anywhere else
//! any time it would leave the stack."
//!
//! - Casting from the graveyard: extension point `mechanics::cast_permission`
//!   ([`cast_permission`]): the card's current abilities (613.1f: a granted
//!   jump-start counts, "each instant and sorcery card in your graveyard
//!   that's exactly two colors has jump-start") let its owner cast it with
//!   the mana cost and the discard (`Cost::DiscardCard`, paid with the
//!   spell's other additional costs, 601.2b / 601.2f-h).
//! - Exiled as it leaves the stack: the permission's `exiled_leaving_stack`,
//!   kept on the stack entry like flashback's (400.7g: also for granted
//!   jump-start).
//!
//! A cast from the graveyard that names an alternative cost uses that
//! cost's own permission (flashback, mayhem, harmonize ...), not
//! jump-start, which pays the mana cost.

use crate::ability::{Ability, Cost, Keyword};
use crate::action::Payment;
use crate::card::CardType;
use crate::ids::{ObjectId, PlayerId};
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;

impl Ability {
    /// Jump-start (rule 702.133a).
    pub fn jump_start() -> Ability {
        Ability::Keyword(Keyword::JumpStart)
    }
}

/// Rule 702.133a: `player` may cast `card` from their graveyard if it has
/// jump-start (now, 613.1f) and the resulting spell is an instant or
/// sorcery, by discarding a card in addition to its other costs; it's then
/// exiled whenever it would leave the stack.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
    payment: &Payment,
) -> Option<CastPermission> {
    if !s.in_graveyard_to_play_from(player, card.zone)
        || payment.alternative.is_some()
        || !casts_from_graveyard(s, card.id)
    {
        return None;
    }
    Some(CastPermission {
        additional_costs: vec![Cost::DiscardCard],
        exiled_leaving_stack: true,
        ..CastPermission::new(false)
    })
}

/// Rule 702.133a: whether `card`, in its owner's graveyard, has jump-start
/// (now, 613.1f) and would be cast as an instant or sorcery spell, so its
/// owner may cast it from there with a discard.
pub(crate) fn casts_from_graveyard(s: &GameState, card: ObjectId) -> bool {
    let Some(obj) = s.object(card) else {
        return false;
    };
    obj.zone == Zone::Graveyard(obj.owner)
        && s.has_keyword(card, Keyword::JumpStart)
        && s.characteristics_arc(card)
            .is_some_and(|c| c.has_type(CardType::Instant) || c.has_type(CardType::Sorcery))
}
