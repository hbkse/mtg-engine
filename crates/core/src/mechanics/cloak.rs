//! Cloak (keyword action 701.58): a builder over
//! `Effect::PutOntoBattlefieldFaceDown`; the face-down permanent is rule
//! 708's (`mechanics::face_down`).
//!
//! - 701.58a: the card is turned face down and put onto the battlefield, a
//!   2/2 creature with ward {2} and no name, subtypes or mana cost: a
//!   cloaked permanent while it stays face down.
//! - 701.58b-d: its controller may turn it face up any time they have
//!   priority for its mana cost if it's a creature card (or for its morph
//!   or disguise cost; `GameAction::TurnFaceUp`).
//! - 701.58e: several cards are cloaked one at a time; 701.58f: one that
//!   can't enter the battlefield stays where it was, face up.
//! - 701.58h: see rule 708.

use crate::effect::{Amount, Effect, Objects, PlayerRef};
use crate::mechanics::face_down::FaceDown;

impl Effect {
    /// "Cloak [these cards]" (rule 701.58a).
    pub fn cloak(what: Objects) -> Effect {
        Effect::PutOntoBattlefieldFaceDown {
            what,
            face_down: FaceDown::Cloak,
            under: None,
            tapped: false,
        }
    }

    /// "Cloak the top [N] card(s) of your library" (rules 701.58a,
    /// 701.58e).
    pub fn cloak_top(count: i32) -> Effect {
        Effect::cloak(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(count)),
        })
    }
}
