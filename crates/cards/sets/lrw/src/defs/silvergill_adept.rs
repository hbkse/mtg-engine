use crate::helpers::*;
use crate::ids::SILVERGILL_ADEPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Silvergill Adept: As an additional cost to cast this spell, reveal a Merfolk card from your hand or pay {3}.
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERGILL_ADEPT,
        "Silvergill Adept",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
        Cost::RevealFromHand(ObjectFilter::card_in_hand().subtype("Merfolk")),
        mana("{3}"),
    ])))
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
