use crate::ids::MYSTIC_SNAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Mystic Snake: Flash
// When this creature enters, counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTIC_SNAKE,
        "Mystic Snake",
        "{1}{G}{U}{U}",
        &["Snake"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::spell()],
            Effect::counter(0),
        )
        .with_text("When this creature enters, counter target spell."),
    )
}
