use crate::ids::PSIONIC_SNOOP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Psionic Snoop: Flash
// When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PSIONIC_SNOOP,
        "Psionic Snoop",
        "{2}{U}",
        &["Human", "Rogue"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::connive())
            .with_text("When this creature enters, it connives."),
    )
}
