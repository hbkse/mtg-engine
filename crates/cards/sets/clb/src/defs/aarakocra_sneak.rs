use crate::ids::AARAKOCRA_SNEAK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aarakocra Sneak: Flying
// When this creature enters, you take the initiative.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AARAKOCRA_SNEAK,
        "Aarakocra Sneak",
        "{3}{U}",
        &["Bird", "Rogue"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::take_the_initiative())
            .with_text("When this creature enters, you take the initiative."),
    )
}
