use crate::ids::GORETUSK_FIREBEAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Goretusk Firebeast: When this creature enters, it deals 4 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORETUSK_FIREBEAST,
        "Goretusk Firebeast",
        "{5}{R}",
        &["Elemental", "Boar", "Beast"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(4, 0),
        )
        .with_text(
            "When this creature enters, it deals 4 damage to target player or planeswalker.",
        ),
    )
}
