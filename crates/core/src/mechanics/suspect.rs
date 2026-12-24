//! Suspect (keyword action 701.60): a designation of a permanent
//! (`GameObject::suspected`, set by `Effect::Suspect`, rules 701.60a-b,
//! 701.60d) that gives it menace and "This creature can't block" for as
//! long as it's suspected (701.60c), in layer 6 like any ability an effect
//! grants (`layers`). It ends as the permanent leaves the battlefield,
//! which makes it a new object (400.7).

use crate::ability::{Ability, Keyword, Restriction, StaticAbility};
use crate::effect::{Effect, Objects};
use crate::target::ObjectFilter;

/// Rule 701.60c: the abilities a suspected permanent has.
pub(crate) fn abilities() -> [Ability; 2] {
    [
        Ability::Keyword(Keyword::Menace),
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }),
    ]
}

impl Effect {
    /// "Suspect [these creatures]" (rule 701.60a).
    pub fn suspect(what: Objects) -> Effect {
        Effect::Suspect {
            what,
            suspected: true,
        }
    }
}
