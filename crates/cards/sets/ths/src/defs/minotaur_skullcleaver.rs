use crate::ids::MINOTAUR_SKULLCLEAVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Minotaur Skullcleaver: Haste
// When this creature enters, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINOTAUR_SKULLCLEAVER,
        "Minotaur Skullcleaver",
        "{2}{R}",
        &["Minotaur", "Berserker"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::pump_self(2, 0))
            .with_text("When this creature enters, it gets +2/+0 until end of turn."),
    )
}
