//! Spectacle (rule 702.137): a static ability that functions on the
//! stack, "You may pay [cost] rather than pay this spell's mana cost if an
//! opponent lost life this turn" (702.137a). It's the card's printed
//! alternative cost (`Ability::AlternativeCost`, chosen with
//! `AlternativeCost::Printed`; 118.9, paid by 601.2b and 601.2f-h) with the
//! condition `Condition::opponent_lost_life_this_turn()` (any life lost this
//! turn counts, whatever the life total is now: the cards' rulings).
//! Spectacle doesn't change when the spell may be cast (118.9a). "If its
//! spectacle cost was paid" is `Condition::spectacle_cost_paid()`, read on
//! the permanent the spell became (400.7d).

use crate::ability::Ability;
use crate::action::AlternativeCost;
use crate::effect::Condition;
use crate::mana::ManaCost;

impl Ability {
    /// "Spectacle [cost]" (rule 702.137a).
    pub fn spectacle(cost: &str) -> Ability {
        Ability::AlternativeCost {
            cost: ManaCost::parse(cost).expect("bad spectacle cost"),
            condition: Some(Condition::opponent_lost_life_this_turn()),
            additional: vec![],
            spend_only_mana_from: None,
        }
    }
}

impl Condition {
    /// "If its spectacle cost was paid" (rule 702.137a): the spell (or the
    /// permanent it became, 400.7d) was cast for its printed alternative
    /// cost, which on a card with spectacle is its spectacle cost.
    pub fn spectacle_cost_paid() -> Condition {
        Condition::AlternativeCostPaid(AlternativeCost::Printed)
    }
}
