use crate::ids::QUEENS_AGENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Queen's Agent: Lifelink
// When this creature enters, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUEENS_AGENT,
        "Queen's Agent",
        "{5}{B}",
        &["Vampire", "Scout"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::when_enters(Effect::explore())
            .with_text("When this creature enters, it explores."),
    )
}
