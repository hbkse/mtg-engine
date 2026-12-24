use crate::ids::REVEL_RUINER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Revel Ruiner: Menace
// When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REVEL_RUINER,
        "Revel Ruiner",
        "{3}{B}",
        &["Octopus", "Rogue"],
        3,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::when_enters(Effect::connive())
            .with_text("When this creature enters, it connives."),
    )
}
