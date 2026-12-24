//! Aftermath (rules 702.127, 702.127a, 709.3a): a keyword on a split
//! card's second half (`Keyword::Aftermath`), three static abilities:
//! "You may cast this half of this split card from your graveyard", "This
//! half of this split card can't be cast from any zone other than a
//! graveyard", and "If this spell was cast from a graveyard, exile it
//! instead of putting it anywhere else any time it would leave the stack."
//!
//! - The half is chosen as the spell is proposed (709.3, `room::begin_casting`),
//!   so from then on the object's characteristics are that half's and its
//!   keyword is what these checks read.
//! - Casting from the graveyard and nowhere else: extension point
//!   `mechanics::cast_permission` ([`cast_refused`] first, then
//!   [`cast_permission`]). Another permission to cast the card from a
//!   graveyard may cast either half; one from any other zone can't cast
//!   this half.
//! - Exiled as it leaves the stack: the cast's `exiled_leaving_stack`
//!   ([`cast_from_a_graveyard`]), kept on the stack entry like flashback's.

use crate::ability::{Ability, Keyword};
use crate::error::InvalidAction;
use crate::ids::PlayerId;
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;

impl Ability {
    /// Aftermath (rule 702.127a), on the half of a split card it's printed
    /// on.
    pub fn aftermath() -> Ability {
        Ability::Keyword(Keyword::Aftermath)
    }
}

/// Rule 702.127a: whether `card` is being cast as a half with aftermath
/// (its characteristics are the half's once the half is chosen, 709.3).
fn casting_aftermath_half(s: &GameState, card: &GameObject) -> bool {
    crate::mechanics::room::cast_half(&card.card).is_some()
        && s.has_keyword(card.id, Keyword::Aftermath)
}

/// Rule 702.127a: "this half of this split card can't be cast from any
/// zone other than a graveyard".
pub(crate) fn cast_refused(s: &GameState, card: &GameObject) -> Result<(), InvalidAction> {
    if casting_aftermath_half(s, card) && !matches!(card.zone, Zone::Graveyard(_)) {
        return Err(InvalidAction::WrongZone { object: card.id });
    }
    Ok(())
}

/// Rule 702.127a: "you may cast this half of this split card from your
/// graveyard"; cast that way it's exiled whenever it would leave the
/// stack.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: &GameObject,
) -> Option<CastPermission> {
    (s.in_graveyard_to_play_from(player, card.zone) && casting_aftermath_half(s, card)).then(|| {
        CastPermission {
            exiled_leaving_stack: true,
            ..CastPermission::new(false)
        }
    })
}

/// Rule 702.127a: "if this spell was cast from a graveyard" (any
/// graveyard, by any permission), it's exiled whenever it would leave the
/// stack.
pub(crate) fn cast_from_a_graveyard(s: &GameState, card: &GameObject) -> bool {
    matches!(card.zone, Zone::Graveyard(_)) && casting_aftermath_half(s, card)
}
