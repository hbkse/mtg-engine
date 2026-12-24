//! Decayed (rule 702.147): `Keyword::Decayed`, which represents a static
//! ability and a triggered ability (702.147a). However the object has the
//! keyword (printed, granted, or from a decayed counter, 122.1b), the
//! layer system gives it the triggered ability "When this creature
//! attacks, sacrifice it at end of combat" once layer 6 is done, one per
//! instance (`layers::compute`); "This creature can't block" is checked
//! with the other "can't block" effects (`GameState::cant_block`).

use crate::ability::{Ability, Trigger};
use crate::effect::{Effect, Objects};
use crate::state::DelayedAt;
use crate::target::ObjectFilter;

/// Rule 702.147a: decayed's triggered ability, "When this creature
/// attacks, sacrifice it at end of combat": a delayed triggered ability
/// (603.7) about this creature, which it sacrifices only if it's still the
/// same object (400.7).
pub(crate) fn attack_trigger() -> Ability {
    Ability::triggered(
        Trigger::attacks(ObjectFilter::attached_self()),
        vec![],
        Effect::delayed(
            DelayedAt::EndOfCombat,
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        ),
    )
    .with_text("When this creature attacks, sacrifice it at end of combat.")
}
