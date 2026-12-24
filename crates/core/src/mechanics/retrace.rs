//! Retrace (rule 702.81): a static ability that functions while the card is
//! in a graveyard: "You may cast this card from your graveyard by
//! discarding a land card as an additional cost to cast it" (702.81a).
//!
//! Built over `Ability::CastFromGraveyardWithCosts` (rule 601.3: an effect
//! allowing it to be cast from another zone, with an additional cost,
//! 118.8): the discard is paid with the spell's other additional costs
//! (601.2b, 601.2f-h), and only when the card is cast from the graveyard.
//! Unlike flashback, nothing exiles the card as it resolves: a retraced
//! spell goes back to the graveyard and can be retraced again.

use crate::ability::{Ability, Cost};
use crate::card::CardType;
use crate::target::ObjectFilter;

impl Ability {
    /// Retrace (rule 702.81a): cast this card from your graveyard by
    /// discarding a land card as an additional cost.
    pub fn retrace() -> Ability {
        Ability::CastFromGraveyardWithCosts(vec![Cost::DiscardMatching(
            ObjectFilter::card_in_hand().with_type(CardType::Land),
        )])
    }
}
