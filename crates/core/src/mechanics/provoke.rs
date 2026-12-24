//! Provoke (rule 702.39): a triggered ability built from an attack trigger,
//! an untap and a block requirement (509.1c) that lasts this combat;
//! nothing in the engine knows about it.
//!
//! - 702.39a: "Whenever this creature attacks, you may choose to have
//!   target creature defending player controls block this creature this
//!   combat if able. If you do, untap that creature."
//! - 702.39b: each instance is its own triggered ability.

use crate::ability::{Ability, Trigger};
use crate::effect::{Effect, Objects};
use crate::target::{ControllerFilter, ObjectFilter, TargetSpec};

impl Ability {
    /// Provoke (rule 702.39a).
    pub fn provoke() -> Ability {
        Self::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Untap(Objects::Target(0)),
                    Effect::UntilEndOfCombat(Box::new(Effect::must_block(
                        Objects::Target(0),
                        Objects::This,
                    ))),
                ])),
            },
        )
        .with_text(
            "Provoke (Whenever this creature attacks, you may have target creature defending player controls untap and block it if able.)",
        )
    }
}
