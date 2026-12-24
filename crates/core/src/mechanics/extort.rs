//! Extort (rule 702.101): a triggered ability, built from `Trigger::casts`
//! and a "you may pay; if you do" (`Effect::PayOrElse`); nothing in the
//! engine knows about it. Rule 702.101b: each instance is its own ability,
//! so each triggers separately.

use crate::ability::{Ability, Trigger, Who};
use crate::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use crate::mana::ManaCost;
use crate::target::ObjectFilter;

impl Ability {
    /// Extort (rule 702.101a): "Whenever you cast a spell, you may pay
    /// {W/B}. If you do, each opponent loses 1 life and you gain life equal
    /// to the total life lost this way."
    pub fn extort() -> Ability {
        Self::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::parse("{W/B}").expect("a hybrid cost"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Fixed(1),
                    }.named("life"),
                    // "The total life lost this way".
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::named("life"),
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)")
    }
}
