//! Detain (rule 701.35): a keyword action built from two continuous
//! effects; nothing in the engine knows about it.
//!
//! 701.35a: "Until the next turn of the controller of that spell or
//! ability, that permanent can't attack or block and its activated
//! abilities can't be activated." Its mana abilities included (602.5).

use crate::ability::Restriction;
use crate::effect::{Effect, Objects};

impl Effect {
    /// "Detain [these permanents]" (rule 701.35a).
    pub fn detain(what: Objects) -> Effect {
        Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
            Effect::restrict(what.clone(), Restriction::CantAttackOrBlock),
            Effect::restrict(what, Restriction::abilities_cant_be_activated()),
        ])))
    }
}
