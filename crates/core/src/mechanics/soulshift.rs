//! Soulshift (rule 702.46): a triggered ability built from a dies trigger
//! and a return from the graveyard; nothing in the engine knows about it.
//!
//! - 702.46a: "When this permanent is put into a graveyard from the
//!   battlefield, you may return target Spirit card with mana value N or
//!   less from your graveyard to your hand."
//! - 702.46b: each instance is its own triggered ability.
//! - "Soulshift X, where X is [amount]": the ability looks back (603.10a),
//!   so X counts the permanents on the battlefield right before this one
//!   left it (`TriggeredAbility::x_is`; Kodama of the Center Tree's
//!   rulings).

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, Objects};
use crate::target::{ObjectFilter, TargetSpec};

impl Ability {
    /// Soulshift N (rule 702.46a).
    pub fn soulshift(n: u32) -> Ability {
        Self::soulshift_ability(
            ObjectFilter::card_in_graveyard().max_mana_value(n),
            &n.to_string(),
        )
    }

    /// "Soulshift X, where X is [amount]" (rule 702.46a, X computed as it
    /// triggers).
    pub fn soulshift_x(x: Amount) -> Ability {
        Self::soulshift_ability(
            ObjectFilter::card_in_graveyard().max_mana_value_amount(Amount::X),
            "X",
        )
        .with_x_is(x)
    }

    fn soulshift_ability(cards: ObjectFilter, n: &str) -> Ability {
        Self::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(cards.subtype("Spirit").you_own())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text(&format!(
            "Soulshift {n} (When this creature dies, you may return target Spirit card with mana value {n} or less from your graveyard to your hand.)"
        ))
    }
}
