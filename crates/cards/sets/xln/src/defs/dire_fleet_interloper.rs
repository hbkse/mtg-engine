use crate::ids::DIRE_FLEET_INTERLOPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dire Fleet Interloper: Menace
// When this creature enters, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRE_FLEET_INTERLOPER,
        "Dire Fleet Interloper",
        "{3}{B}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(Effect::explore())
            .with_text("When this creature enters, it explores."),
    )
}
