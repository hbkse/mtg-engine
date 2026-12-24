use crate::helpers::*;
use crate::ids::DARING_BUCCANEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Daring Buccaneer: As an additional cost to cast this spell, reveal a Pirate card from your hand or pay {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARING_BUCCANEER,
        "Daring Buccaneer",
        "{R}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
        Cost::RevealFromHand(ObjectFilter::card_in_hand().subtype("Pirate")),
        mana("{2}"),
    ])))
}
