//! Recover (rule 702.59): "Recover [cost]" means "When a creature is put
//! into your graveyard from the battlefield, you may pay [cost]. If you
//! do, return this card from your graveyard to your hand. Otherwise, exile
//! this card" (702.59a); it functions only while the card is in a
//! graveyard.
//!
//! How it's built: a builder over existing primitives, a triggered ability
//! that functions from the graveyard (`Ability::triggered_from_graveyard`)
//! on a creature you own dying (it goes to its owner's graveyard, 404.2),
//! whose effect is `Effect::PayOrElse` (118.12): paid, the card returns to
//! its owner's hand; otherwise it's exiled. A card that has left the
//! graveyard since is a new object (400.7): neither happens to it.

use crate::ability::{Ability, Trigger};
use crate::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use crate::mana::ManaCost;
use crate::target::ObjectFilter;

impl Ability {
    /// "Recover [mana cost]" (rule 702.59a).
    pub fn recover(cost: &str) -> Ability {
        Self::recover_with(ResolutionCost::Mana {
            mana: ManaCost::parse(cost).expect("bad recover cost"),
            life: 0,
        })
        .with_text(&format!("Recover {cost}"))
    }

    /// "Recover—[cost]" (rule 702.59a), any cost paid as an ability
    /// resolves ("Recover—Pay half your life, rounded up"); the caller
    /// adds the text.
    pub fn recover_with(cost: ResolutionCost) -> Ability {
        Self::triggered_from_graveyard(
            Trigger::dies(ObjectFilter::creature().you_own()),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost,
                then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                otherwise: Some(Box::new(Effect::exile(Objects::This))),
            },
        )
    }
}
