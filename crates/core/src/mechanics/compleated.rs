//! Compleated (rules 702.150, 702.150a): "If this permanent would enter with one or
//! more loyalty counters on it and the player who cast it chose to pay life
//! for any part of its cost represented by Phyrexian mana symbols, it
//! instead enters the battlefield with that many loyalty counters minus two
//! for each of those mana symbols."
//!
//! - The keyword is `Keyword::Compleated` (`Ability::compleated()`).
//! - The spell remembers how many Phyrexian symbols (hybrid Phyrexian ones
//!   included, 107.4f) were paid with life (`CostsPaid::phyrexian_life`,
//!   set as it's cast, 601.2h; carried to the permanent, 400.7d). A
//!   permanent that wasn't cast (put onto the battlefield, or a copy of a
//!   spell) paid none.
//! - The replacement is one of the permanent's own "enters with" effects
//!   (614.1c, 113.6h), through the extension point
//!   `mechanics::own_entering_counter_modifications` ([`modification`]): it
//!   applies once its loyalty counters are there (306.5b), in the order of
//!   rule 616.1 with the other effects on how it enters. A permanent left
//!   with no loyalty is put into its owner's graveyard as a state-based
//!   action (704.5i).

use crate::ability::{Ability, Instead, Keyword};
use crate::card::CardDefinition;
use crate::effect::Amount;
use crate::object::{CounterKind, GameObject};

impl Ability {
    /// Compleated (rule 702.150a).
    pub fn compleated() -> Ability {
        Ability::Keyword(Keyword::Compleated)
    }
}

/// Rule 702.150a: for a permanent with compleated (at `index` among its
/// abilities as it would exist on the battlefield, 614.12) that would enter
/// with loyalty counters, "that many minus two for each" Phyrexian symbol
/// its caster paid with life.
pub(crate) fn modification(
    obj: &GameObject,
    chars: &CardDefinition,
    entering_with: &[(CounterKind, u32)],
) -> Option<(usize, CounterKind, Instead)> {
    let index = chars
        .abilities
        .iter()
        .position(|a| *a == Ability::Keyword(Keyword::Compleated))?;
    let paid = if obj.cast {
        obj.costs_paid.phyrexian_life
    } else {
        0
    };
    let loyalty = entering_with
        .iter()
        .any(|(kind, n)| *kind == CounterKind::Loyalty && *n > 0);
    (paid > 0 && loyalty).then(|| {
        (
            index,
            CounterKind::Loyalty,
            Instead::Plus(Amount::Fixed(-2 * paid as i32)),
        )
    })
}
