use crate::ids::PRIMORDIAL_PACHYDERM;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Primordial Pachyderm: Reach, trample
// When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMORDIAL_PACHYDERM,
        "Primordial Pachyderm",
        "{3}{G}",
        &["Elephant", "Avatar"],
        4,
        4,
    )
    .with_keywords(&[Reach, Trample])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
