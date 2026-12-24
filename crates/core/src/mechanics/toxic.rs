//! Toxic (rule 702.164): `Ability::Toxic(n)`, written with
//! `Ability::toxic(n)`.
//!
//! - 702.164a: toxic is a static ability written "toxic N". It's part of
//!   the creature's characteristics like any ability, so it's printed, or
//!   granted and removed through the layers (613.1f).
//! - 702.164b: the creature's total toxic value is the sum of the N of
//!   every toxic ability it has (`CardDefinition::total_toxic_value`).
//!   "Its total toxic value" is `Quantity::TotalToxicValue`; "with toxic" /
//!   "has toxic" is a total toxic value of at least 1 (`Predicate::Toxic`,
//!   `ObjectFilter::with_toxic`).
//! - 702.164c / 120.3g: combat damage dealt to a player by a creature with
//!   toxic makes its controller give that player that many poison counters,
//!   in addition to the damage's other results (`engine::damage`, the one
//!   place damage to a player is dealt).

use crate::ability::Ability;
use crate::card::CardDefinition;

impl Ability {
    /// Toxic N (rule 702.164a).
    pub fn toxic(n: u32) -> Ability {
        Ability::Toxic(n)
    }
}

impl CardDefinition {
    /// Rule 702.164b: the sum of the N values of its toxic abilities (0
    /// without any).
    pub fn total_toxic_value(&self) -> u32 {
        self.abilities
            .iter()
            .map(|a| match a {
                Ability::Toxic(n) => *n,
                _ => 0,
            })
            .sum()
    }
}
