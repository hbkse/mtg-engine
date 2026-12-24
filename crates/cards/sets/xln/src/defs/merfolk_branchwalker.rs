use crate::ids::MERFOLK_BRANCHWALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Merfolk Branchwalker: When this creature enters, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_BRANCHWALKER,
        "Merfolk Branchwalker",
        "{1}{G}",
        &["Merfolk", "Scout"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::explore())
            .with_text("When this creature enters, it explores."),
    )
}
