//! Transfigure (rule 702.71): "Transfigure [cost]" means "[Cost], Sacrifice
//! this permanent: Search your library for a creature card with the same
//! mana value as this permanent and put it onto the battlefield. Then
//! shuffle. Activate only as a sorcery" (702.71a).
//!
//! A builder over an activated ability: "this permanent", sacrificed as a
//! cost, is `Objects::PaidForCost`, whose mana value is read as it last
//! existed on the battlefield (608.2h).

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::card::CardType;
use crate::effect::{Amount, CardDestination, Effect, Objects, Quantity};
use crate::mana::ManaCost;
use crate::target::ObjectFilter;

impl Ability {
    /// Transfigure [cost] (rule 702.71a).
    pub fn transfigure(cost: &str) -> Ability {
        let mana = ManaCost::parse(cost).expect("bad transfigure cost");
        Ability::Activated(ActivatedAbility {
            text: Some(format!("Transfigure {mana}")),
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Mana(mana), Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .mana_value_amount(Amount::Quantity {
                            of: Objects::PaidForCost,
                            what: Quantity::ManaValue,
                        }),
                    1,
                    CardDestination::Battlefield,
                ),
            )
        })
    }
}
