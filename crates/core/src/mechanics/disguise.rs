//! Disguise (rule 702.168): the keyword ([`Ability::disguise`]); casting
//! the card face down for {3} and turning it face up for its disguise cost
//! are rule 708's (`mechanics::face_down`).
//!
//! - 702.168a-c: the card may be cast face down, a 2/2 creature with ward
//!   {2} and no name, subtypes or mana cost, for {3}
//!   (`AlternativeCost::Disguise`), from any zone it could be cast from.
//! - 702.168d: its controller may turn it face up any time they have
//!   priority, a special action, by paying its disguise cost
//!   (`GameAction::TurnFaceUp` with `AlternativeCost::Disguise`).
//! - 702.168e: an X in the disguise cost is chosen as the special action
//!   is taken (`GameAction::TurnFaceUp`'s `x`) and kept as the permanent's
//!   X (`GameObject::x`), which its other abilities refer to.
//! - "This cost is reduced by {1} for each ..." (118.7a: generic mana only)
//!   is `Ability::DisguiseCostsLess` ([`Ability::disguise_costs_less`]).
//! - 702.168f: see rule 708.

use crate::ability::Ability;
use crate::effect::Amount;
use crate::mana::ManaCost;

impl Ability {
    /// Disguise [cost] (rule 702.168a).
    pub fn disguise(cost: &str) -> Ability {
        Ability::Disguise(ManaCost::parse(cost).expect("bad disguise cost"))
    }

    /// "Disguise [cost]. This cost is reduced by {1} for each [amount]"
    /// (rules 702.168a, 118.7a).
    pub fn disguise_costs_less(cost: &str, less: Amount) -> Ability {
        Ability::DisguiseCostsLess {
            cost: ManaCost::parse(cost).expect("bad disguise cost"),
            less,
        }
    }

    /// Rule 702.168a: whether this is a disguise ability.
    pub fn is_disguise(&self) -> bool {
        matches!(
            self,
            Ability::Disguise(_) | Ability::DisguiseCostsLess { .. }
        )
    }
}
