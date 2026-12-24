use crate::ids::JADELIGHT_SPELUNKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Jadelight Spelunker: When this creature enters, it explores X times. (To have it explore, reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADELIGHT_SPELUNKER,
        "Jadelight Spelunker",
        "{X}{G}",
        &["Merfolk", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Repeat {
            times: Amount::Quantity {
                of: Objects::This,
                what: Quantity::ValueOfX,
            },
            effect: Box::new(Effect::explore()),
        })
        .with_text("When this creature enters, it explores X times."),
    )
}
