//! Boast (rule 702.142): an activated ability with two activation
//! restrictions (rule 602.5b "only once each turn", and "only if this
//! creature attacked this turn"); nothing in the engine knows about it.

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::effect::{Condition, Effect, Objects};
use crate::target::{ObjectFilter, TargetSpec};

impl Ability {
    /// "Boast — [Cost]: [Effect]" (rule 702.142a): "[Cost]: [Effect].
    /// Activate only if this creature attacked this turn and only once each
    /// turn." The card gives its text with `with_text`.
    pub fn boast(costs: Vec<Cost>, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            boast: true,
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().attacked_this_turn(),
            }),
            ..ActivatedAbility::new(costs, targets, effect)
        })
    }
}
