use crate::helpers::*;
use crate::ids::FLAMEKIN_BLADEWHIRL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Flamekin Bladewhirl: As an additional cost to cast this spell, reveal an Elemental card from your hand or pay {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEKIN_BLADEWHIRL,
        "Flamekin Bladewhirl",
        "{R}",
        &["Elemental", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
        Cost::RevealFromHand(ObjectFilter::card_in_hand().subtype("Elemental")),
        mana("{3}"),
    ])))
}
