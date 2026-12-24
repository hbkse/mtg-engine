use crate::helpers::*;
use crate::ids::BLOODTHORN_FLAIL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bloodthorn Flail: Equipped creature gets +2/+1.
// Equip—Pay {3} or discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLOODTHORN_FLAIL, "Bloodthorn Flail", "{B}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        // Rules 702.6a / 118.8: the {3} unless a card is discarded.
        .with_ability(Ability::equip_with(
            vec![Cost::DiscardOrPay {
                filter: ObjectFilter::card_in_hand(),
                mana: cost("{3}"),
            }],
            "Pay {3} or discard a card",
            false,
        ))
}
