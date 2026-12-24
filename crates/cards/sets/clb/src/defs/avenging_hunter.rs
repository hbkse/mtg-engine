use crate::helpers::*;
use crate::ids::AVENGING_HUNTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Avenging Hunter: Trample
// When this creature enters, you take the initiative.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVENGING_HUNTER,
        "Avenging Hunter",
        "{4}{G}",
        &["Dragon", "Ranger"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::take_the_initiative())
            .with_text("When this creature enters, you take the initiative."),
    )
}
