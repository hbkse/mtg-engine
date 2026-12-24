use crate::ids::MOSSBEARD_ANCIENT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mossbeard Ancient: Trample
// When this creature enters, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOSSBEARD_ANCIENT,
        "Mossbeard Ancient",
        "{5}{G}{G}",
        &["Treefolk"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::gain_life(5))
            .with_text("When this creature enters, you gain 5 life."),
    )
}
