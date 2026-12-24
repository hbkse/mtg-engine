use crate::ids::THE_PRISMATIC_PIPER;
use mtg_engine_core::ability::{Ability, CommanderText, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// The Prismatic Piper: If The Prismatic Piper is your commander, choose a color before the game begins. The Prismatic Piper is the chosen color.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_PRISMATIC_PIPER,
        "The Prismatic Piper",
        "{5}",
        &["Shapeshifter"],
        3,
        3,
    )
    .legendary()
    // Rule 903.4b: it isn't a commander, so no color is chosen: colorless.
    .with_ability(Ability::Static(StaticAbility::IfCommander(
        CommanderText::ChosenColor,
    )))
    .with_keywords(&[Keyword::Partner])
}
