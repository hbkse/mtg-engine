use crate::helpers::*;
use crate::ids::SCROLL_OF_ORIGINS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Scroll of Origins: {2}, {T}: Draw a card if you have seven or more cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCROLL_OF_ORIGINS, "Scroll of Origins", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::when(cards_in_hand_at_least(7), Effect::draw(1)),
        )
        .with_text("{2}, {T}: Draw a card if you have seven or more cards in hand."),
    )
}
