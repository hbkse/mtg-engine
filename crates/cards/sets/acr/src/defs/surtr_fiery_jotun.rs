use crate::helpers::*;
use crate::ids::SURTR_FIERY_JOTUN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Surtr, Fiery Jötun: Trample (This creature can deal excess combat damage to the player it's attacking.)
// Whenever you cast a historic spell, Surtr deals 3 damage to any target. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURTR_FIERY_JOTUN,
        "Surtr, Fiery Jötun",
        "{3}{R}{R}",
        &["Giant", "God", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            historic_spell_cast(),
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("Whenever you cast a historic spell, Surtr deals 3 damage to any target. (Artifacts, legendaries, and Sagas are historic.)"),
    )
}
