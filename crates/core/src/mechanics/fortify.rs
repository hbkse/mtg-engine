//! Fortify (rule 702.67): "Fortify [cost]" means "[Cost]: Attach this
//! Fortification to target land you control. Activate only as a sorcery"
//! (702.67a). Rule 301.6: a Fortification can be attached only to a land;
//! one attached to anything else (or that's also a creature) becomes
//! unattached as a state-based action (704.5n). "Fortified land" is the
//! permanent it's attached to (`ObjectFilter::attached()`).
//!
//! The keyword is a builder over an activated ability (`Effect::Attach`);
//! the attachment rule is read by `engine::resolve::effects::attach` and
//! the state-based actions through [`can_fortify`].

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::card::CardType;
use crate::effect::{Effect, Objects};
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::state::GameState;
use crate::target::{ObjectFilter, TargetSpec};

impl Ability {
    /// Fortify [cost] (rule 702.67a).
    pub fn fortify(cost: &str) -> Ability {
        let mana = ManaCost::parse(cost).expect("bad fortify cost");
        Ability::Activated(ActivatedAbility {
            text: Some(format!("Fortify {mana}")),
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Mana(mana)],
                vec![
                    TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                        .you_control(),
                ],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
        })
    }
}

/// Rule 301.6: whether `id` is a Fortification now.
pub(crate) fn is_fortification(s: &GameState, id: ObjectId) -> bool {
    s.characteristics_arc(id)
        .is_some_and(|c| c.subtypes.iter().any(|t| t == "Fortification"))
}

/// Rule 301.6: whether the Fortification `what` may be attached to `to`: a
/// land other than itself, and it isn't a creature.
pub(crate) fn can_fortify(s: &GameState, what: ObjectId, to: ObjectId) -> bool {
    to != what
        && !s.is_creature(what)
        && s.object(to).is_some_and(|o| o.is_on_battlefield())
        && s.characteristics_arc(to)
            .is_some_and(|c| c.has_type(CardType::Land))
}
