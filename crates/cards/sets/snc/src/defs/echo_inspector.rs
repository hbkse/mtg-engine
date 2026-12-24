use crate::ids::ECHO_INSPECTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Echo Inspector: Flying
// When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECHO_INSPECTOR,
        "Echo Inspector",
        "{3}{U}",
        &["Bird", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::connive())
            .with_text("When this creature enters, it connives."),
    )
}
