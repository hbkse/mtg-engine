//! Aura swap (rule 702.65): "Aura swap [cost]" means "[Cost]: You may
//! exchange this permanent with an Aura card in your hand" (702.65a); if
//! either half of the exchange can't be completed, the ability has no
//! effect (702.65b).
//!
//! A builder over an activated ability: "you may" (`Effect::Optional`),
//! the Aura card chosen from the hand as it resolves
//! (`Effect::ChooseObjects`), then `Effect::AuraSwap`, which does both
//! halves or neither. The new Aura isn't cast and doesn't target: it
//! enters attached to what this Aura was attached to (303.4f, 701.12e).

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::effect::{Amount, Effect, Objects, PlayerRef};
use crate::mana::ManaCost;
use crate::target::ObjectFilter;

impl Ability {
    /// Aura swap [cost] (rule 702.65a).
    pub fn aura_swap(cost: &str) -> Ability {
        let mana = ManaCost::parse(cost).expect("bad aura swap cost");
        Ability::Activated(ActivatedAbility {
            text: Some(format!("Aura swap {mana}")),
            ..ActivatedAbility::new(
                vec![Cost::Mana(mana)],
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: ObjectFilter::card_in_hand().you_own().subtype("Aura"),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::AuraSwap {
                            with: Objects::named("chosen"),
                        },
                    ])),
                },
            )
        })
    }
}
