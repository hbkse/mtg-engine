use crate::ids::AKOUM_BOULDERFOOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Akoum Boulderfoot: When this creature enters, it deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKOUM_BOULDERFOOT,
        "Akoum Boulderfoot",
        "{4}{R}{R}",
        &["Giant", "Warrior"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature enters, it deals 1 damage to any target."),
    )
}
