use crate::helpers::*;
use crate::ids::GOLDMEADOW_STALWART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Goldmeadow Stalwart: As an additional cost to cast this spell, reveal a Kithkin card from your hand or pay {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDMEADOW_STALWART,
        "Goldmeadow Stalwart",
        "{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
        Cost::RevealFromHand(ObjectFilter::card_in_hand().subtype("Kithkin")),
        mana("{3}"),
    ])))
}
