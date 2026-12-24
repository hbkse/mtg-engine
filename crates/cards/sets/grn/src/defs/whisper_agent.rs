use crate::ids::WHISPER_AGENT;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Whisper Agent: Flash
// When this creature enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHISPER_AGENT,
        "Whisper Agent",
        "{1}{U/B}{U/B}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters, surveil 1."),
    )
}
