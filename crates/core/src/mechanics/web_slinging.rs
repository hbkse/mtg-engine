//! Web-slinging (rule 702.188): "Web-slinging [cost]" means "You may cast
//! this spell by paying [cost] and returning a tapped creature you control
//! to its owner's hand rather than paying its mana cost."
//!
//! - The alternative cost (118.9, chosen with `AlternativeCost::WebSlinging`):
//!   extension point `mechanics::alternative_cost` ([`cost`]).
//! - The creature returned is named in the payment
//!   (`AdditionalCost::Return`), checked and returned with the other costs
//!   (601.2h) through `mechanics::declared_costs` / `pay_declared_costs`
//!   ([`returnable`]); the spell (and the permanent it becomes) remembers
//!   it (`CostsPaid::returned`): "the returned creature" is
//!   `Objects::ReturnedForCost`, judged by last known information (608.2h).
//! - "If it was cast using web-slinging" is
//!   `Condition::AlternativeCostPaid(AlternativeCost::WebSlinging)`.
//! - "Each legendary spell you cast has web-slinging" is
//!   `StaticAbility::SpellsYouCastHave` (610.5: the spell has it as it's
//!   cast, so the cost can be paid).

use crate::ability::Ability;
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::state::GameState;

impl Ability {
    /// Web-slinging [cost] (rule 702.188a).
    pub fn web_slinging(cost: &str) -> Ability {
        Ability::WebSlinging(ManaCost::parse(cost).expect("bad web-slinging cost"))
    }
}

/// Rule 702.188a: the web-slinging cost replaces the mana cost (118.9a);
/// `abilities` are the spell's as it's cast (610.5: a granted web-slinging
/// counts).
pub(crate) fn cost(abilities: &[Ability]) -> Result<ManaCost, InvalidAction> {
    abilities
        .iter()
        .find_map(|a| match a {
            Ability::WebSlinging(cost) => Some(cost.clone()),
            _ => None,
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-web-slinging"),
        })
}

/// Rule 702.188a: a tapped creature `player` controls.
pub(crate) fn returnable(s: &GameState, player: PlayerId, id: ObjectId) -> bool {
    s.object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.controller == player && o.tapped)
        && s.is_creature(id)
}
