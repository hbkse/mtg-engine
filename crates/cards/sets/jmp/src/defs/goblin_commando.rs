use crate::ids::GOBLIN_COMMANDO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Goblin Commando: When this creature enters, it deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_COMMANDO,
        "Goblin Commando",
        "{4}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text("When this creature enters, it deals 2 damage to target creature."),
    )
}
