//! Frenzy (rule 702.68): a triggered ability built from
//! `Trigger::AttacksAndIsntBlocked` (the attacker is the extra object) and
//! a +N/+0 pump of it; nothing in the engine knows about it.
//!
//! - 702.68a: "Frenzy N" means "Whenever this creature attacks and isn't
//!   blocked, it gets +N/+0 until end of turn."
//! - 702.68b: each instance triggers separately (each is its own triggered
//!   ability, 603.2), so a granted instance ("All Sliver creatures have
//!   frenzy 1") adds to a printed one.

use crate::ability::{Ability, Trigger};
use crate::effect::{Effect, Objects};
use crate::target::ObjectFilter;

impl Ability {
    /// Frenzy N (rule 702.68a).
    pub fn frenzy(n: u32) -> Ability {
        Self::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            // The attacker is the event's object, after the (no) targets.
            Effect::pump(Objects::Triggering, n as i32, 0),
        )
        .with_text(&format!(
            "Frenzy {n} (Whenever this creature attacks and isn't blocked, it gets +{n}/+0 until end of turn.)"
        ))
    }
}

/// The N of a keyword ability written "[Name] N (...)" whose builder is
/// `build`, if `ability` is one.
pub(crate) fn keyword_n(ability: &Ability, name: &str, build: fn(u32) -> Ability) -> Option<u32> {
    let Ability::Triggered(t) = ability else {
        return None;
    };
    let n = t
        .text
        .as_deref()?
        .strip_prefix(name)?
        .strip_prefix(' ')?
        .split(' ')
        .next()?
        .parse()
        .ok()?;
    (*ability == build(n)).then_some(n)
}

/// `KeywordAbility::Frenzy`: whether the ability is a frenzy ability.
pub(crate) fn is_frenzy(ability: &Ability) -> bool {
    keyword_n(ability, "Frenzy", Ability::frenzy).is_some()
}
