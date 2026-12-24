//! Transmute (rule 702.53): "Transmute [cost]" means "[Cost], Discard this
//! card: Search your library for a card with the same mana value as the
//! discarded card, reveal that card, and put it into your hand. Then
//! shuffle. Activate only as a sorcery" (702.53a). It functions only while
//! the card is in its owner's hand (702.53b), which its discard cost
//! already requires.
//!
//! A builder over an activated ability: "the discarded card" is
//! `Objects::PaidForCost` (400.7j), its mana value read as it is in the
//! graveyard (a split card's combined, an X counted as 0, 202.3e); the
//! search puts the found card into the hand (701.23).

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::effect::{Amount, CardDestination, Effect, Objects, Quantity};
use crate::mana::ManaCost;
use crate::target::ObjectFilter;

impl Ability {
    /// Transmute [cost] (rule 702.53a).
    pub fn transmute(cost: &str) -> Ability {
        let mana = ManaCost::parse(cost).expect("bad transmute cost");
        Ability::Activated(ActivatedAbility {
            text: Some(format!("Transmute {mana}")),
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Mana(mana), Cost::DiscardThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().mana_value_amount(Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::ManaValue,
                    }),
                    1,
                    CardDestination::Hand,
                ),
            )
        })
    }
}
