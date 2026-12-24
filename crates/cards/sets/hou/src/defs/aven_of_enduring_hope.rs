use crate::ids::AVEN_OF_ENDURING_HOPE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Aven of Enduring Hope: Flying
// When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_OF_ENDURING_HOPE,
        "Aven of Enduring Hope",
        "{4}{W}",
        &["Bird", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
