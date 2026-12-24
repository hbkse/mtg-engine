//! Absorb (rule 702.64): a static prevention ability
//! (`StaticAbility::Prevent`, 615.10: N of each damage event) built by
//! `Ability::absorb`; nothing in the engine knows about it.
//!
//! - 702.64a: "Absorb N" means "If a source would deal damage to this
//!   creature, prevent N of that damage."
//! - 702.64b: it prevents N of the damage from each source at each time:
//!   the prevention names any source (`from`), so it applies to each
//!   source's damage separately (`StaticAbility::Prevent`, 510.2).
//! - 702.64c: several instances each apply separately (each is its own
//!   prevention effect).

use crate::ability::{Ability, PreventionAmount, StaticAbility};
use crate::effect::Amount;
use crate::target::{FilterZone, ObjectFilter};

impl Ability {
    /// Absorb N (rule 702.64a).
    pub fn absorb(n: u32) -> Ability {
        Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
            from: Some(ObjectFilter::in_zone(FilterZone::Any)),
            amount: PreventionAmount::N(Amount::Fixed(n as i32)),
            then: None,
        })
    }
}

/// `KeywordAbility::Absorb`: whether the ability is an absorb ability.
pub(crate) fn is_absorb(ability: &Ability) -> bool {
    match ability {
        Ability::Static(StaticAbility::Prevent {
            amount: PreventionAmount::N(Amount::Fixed(n)),
            ..
        }) => u32::try_from(*n).is_ok_and(|n| *ability == Ability::absorb(n)),
        _ => false,
    }
}
