//! Exalted (rule 702.83): a triggered ability, built from
//! `Trigger::attacks_alone` and a pump of the attacker (the event's object,
//! which rides after the ability's targets); nothing in the engine knows
//! about it. "Attacks alone" is rule 702.83b (506.5). Each instance is its
//! own triggered ability, so several instances trigger separately (603.2).

use crate::ability::{Ability, Keyword, Trigger};
use crate::effect::{Effect, Objects};
use crate::target::ObjectFilter;

impl Ability {
    /// Exalted (rule 702.83a): "Whenever a creature you control attacks
    /// alone, that creature gets +1/+1 until end of turn."
    pub fn exalted() -> Ability {
        Self::triggered(
            Trigger::attacks_alone(ObjectFilter::creature().you_control()),
            vec![],
            // The attacker is the event's object, after the (no) targets.
            Effect::pump(Objects::Triggering, 1, 1),
        )
        .with_text(
            "Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)",
        )
    }

    /// Rule 122.1b: what a keyword counter ("a flying counter") gives the
    /// object, by the counter's name.
    pub(crate) fn from_counter_name(name: &str) -> Option<Ability> {
        match name {
            "exalted" => Some(Ability::exalted()),
            _ => Keyword::from_counter_name(name)
                .map(Ability::Keyword)
                .or_else(|| super::hexproof::from_counter_name(name)),
        }
    }
}
