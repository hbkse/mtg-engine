use crate::ids::TISHANAS_WAYFINDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Tishana's Wayfinder: When this creature enters, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TISHANAS_WAYFINDER,
        "Tishana's Wayfinder",
        "{2}{G}",
        &["Merfolk", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::explore())
            .with_text("When this creature enters, it explores."),
    )
}
