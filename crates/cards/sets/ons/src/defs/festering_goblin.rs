use crate::ids::FESTERING_GOBLIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Festering Goblin: When this creature dies, target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FESTERING_GOBLIN,
        "Festering Goblin",
        "{B}",
        &["Zombie", "Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("When this creature dies, target creature gets -1/-1 until end of turn."),
    )
}
