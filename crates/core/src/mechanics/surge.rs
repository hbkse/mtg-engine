//! Surge (rule 702.117): a static ability that functions on the stack,
//! "You may cast this spell by paying [cost] rather than its mana cost if
//! you or a teammate has cast another spell this turn" (702.117a). It's the
//! card's printed alternative cost (`Ability::AlternativeCost`, chosen with
//! `AlternativeCost::Printed`; 118.9, paid by 601.2b and 601.2f-h) with the
//! condition that a spell was cast this turn by its caster: judged as the
//! cost is chosen (601.2b), before this spell becomes cast (601.2i), so it
//! never counts itself; a spell countered or still on the stack counts
//! ("cast", not "resolved"). "If its surge cost was paid" is
//! `Condition::surge_cost_paid()`, read on the permanent the spell became
//! (400.7d).

use crate::ability::{Ability, Who};
use crate::action::AlternativeCost;
use crate::effect::Condition;
use crate::event::{EventFilter, Window};
use crate::mana::ManaCost;
use crate::target::ObjectFilter;

impl Ability {
    /// "Surge [cost]" (rule 702.117a).
    pub fn surge(cost: &str) -> Ability {
        Ability::AlternativeCost {
            cost: ManaCost::parse(cost).expect("bad surge cost"),
            condition: Some(Condition::Happened {
                event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                window: Window::ThisTurn,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        }
    }
}

impl Condition {
    /// "If its surge cost was paid" (rule 702.117a): the spell (or the
    /// permanent it became, 400.7d) was cast for its printed alternative
    /// cost, which on a card with surge is its surge cost.
    pub fn surge_cost_paid() -> Condition {
        Condition::AlternativeCostPaid(AlternativeCost::Printed)
    }
}
