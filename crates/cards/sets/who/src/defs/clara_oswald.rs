use crate::ids::CLARA_OSWALD;
use mtg_engine_core::ability::{Ability, CommanderText, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Clara Oswald: Impossible Girl — If Clara Oswald is your commander, choose a color before the game begins. Clara Oswald is the chosen color.
// If a triggered ability of a Doctor you control triggers, that ability triggers an additional time.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLARA_OSWALD,
        "Clara Oswald",
        "{6}",
        &["Human", "Advisor"],
        2,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::IfCommander(
        CommanderText::ChosenColor,
    )))
    // Rule 603.2d.
    .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
        sources: ObjectFilter::permanent().subtype("Doctor").you_control(),
        cause: None,
    }))
    .with_keywords(&[Keyword::DoctorsCompanion])
}
