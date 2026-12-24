use crate::helpers::*;
use crate::ids::INVASION_REINFORCEMENTS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;

// Invasion Reinforcements: Flash
// When this creature enters, create a 1/1 white Ally creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INVASION_REINFORCEMENTS,
        "Invasion Reinforcements",
        "{1}{W}",
        &["Human", "Warrior", "Ally"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], create_ally(1))
            .with_text("When this creature enters, create a 1/1 white Ally creature token."),
    )
}
