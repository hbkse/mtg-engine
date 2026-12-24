//! Flanking (rule 702.25): a triggered ability built from
//! `Trigger::BecomesBlocked` (509.3d: once for each creature blocking it,
//! that blocker is the extra object) and a -1/-1 pump of the blocker;
//! nothing in the engine knows about it.
//!
//! - 702.25a: "Whenever this creature becomes blocked by a creature without
//!   flanking, the blocking creature gets -1/-1 until end of turn." "Without
//!   flanking" is `KeywordAbility::Flanking` (`is_flanking`), judged as the
//!   creature blocks (509.3f).
//! - 702.25b: each instance is its own triggered ability, so several
//!   instances (printed, or granted by "creatures with flanking have
//!   flanking") trigger separately (603.2).

use crate::ability::{Ability, KeywordAbility, Trigger};
use crate::effect::{Effect, Objects};
use crate::target::ObjectFilter;

impl Ability {
    /// Flanking (rule 702.25a).
    pub fn flanking() -> Ability {
        Self::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: Some(
                    ObjectFilter::creature()
                        .with_keyword_ability(KeywordAbility::Flanking, false),
                ),
            },
            vec![],
            // The blocker is the event's object, after the (no) targets.
            Effect::pump(Objects::Triggering, -1, -1),
        )
        .with_text(
            "Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)",
        )
    }
}

/// `KeywordAbility::Flanking`: whether the ability is a flanking ability.
pub(crate) fn is_flanking(ability: &Ability) -> bool {
    *ability == Ability::flanking()
}
