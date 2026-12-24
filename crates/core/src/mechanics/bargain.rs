//! Bargain (rule 702.166): a static ability that functions while the
//! spell with it is on the stack (702.166a). "Bargain" means "As an
//! additional cost to cast this spell, you may sacrifice an artifact,
//! enchantment, or token", paid under the usual rules for additional costs
//! (601.2b, 601.2f-h).
//!
//! It's built from existing pieces: the keyword is an optional additional
//! cost (`Ability::OptionalAdditionalCost(Cost::SacrificeMatching(..))`,
//! rule 118.8b), chosen in the payment with `AdditionalCost::OptionalCost`
//! and the permanent named with `AdditionalCost::Sacrifice`. A spell whose
//! controller declared the intention to pay it has been "bargained"
//! (702.166b); that is the spell's record that its optional additional cost
//! was paid (`CostsPaid::optional_additional`), so "if this spell was
//! bargained" is [`Condition::bargained`]. "This spell costs {N} less to
//! cast if it's bargained" is `Ability::CostsLess { condition:
//! Some(Condition::bargained()) }`: the intention is declared (601.2b)
//! before the total cost is determined (601.2f), so the reduction sees it.
//! Rule 702.166d: a target of a part that has its effect only if the spell
//! was bargained is chosen only then (`TargetSpec::if_bargained`).

use crate::ability::{Ability, Cost};
use crate::card::CardType;
use crate::effect::Condition;
use crate::target::{FilterZone, ObjectFilter};

impl Ability {
    /// Bargain (rule 702.166a): "As an additional cost to cast this spell,
    /// you may sacrifice an artifact, enchantment, or token."
    pub fn bargain() -> Ability {
        let any = || ObjectFilter::in_zone(FilterZone::Any);
        Ability::OptionalAdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().you_control().any_of(vec![
                any().any_type(&[CardType::Artifact, CardType::Enchantment]),
                any().token(true),
            ]),
        ))
    }
}

impl Condition {
    /// "If this spell was bargained" (rule 702.166b: its controller declared
    /// the intention to pay its bargain cost), of the spell the source is
    /// or was: what the abilities of an object with bargain that say what
    /// happens if it was bargained ask (702.166c).
    pub fn bargained() -> Condition {
        Condition::AdditionalCostPaid
    }
}

impl crate::target::TargetSpec {
    /// Rule 702.166d: a target of a part that has its effect only if the
    /// spell was bargained: chosen only if it is.
    pub fn if_bargained(mut self) -> Self {
        self.optional_cost = Some(true);
        self
    }
    /// The target a bargained version replaces: chosen only if the spell
    /// isn't bargained (rule 601.2c).
    pub fn unless_bargained(mut self) -> Self {
        self.optional_cost = Some(false);
        self
    }
}
