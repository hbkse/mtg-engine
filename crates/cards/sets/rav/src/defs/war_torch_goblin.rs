use crate::helpers::*;
use crate::ids::WAR_TORCH_GOBLIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// War-Torch Goblin: {R}, Sacrifice this creature: It deals 2 damage to target blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_TORCH_GOBLIN,
        "War-Torch Goblin",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
            Effect::damage(2, 0),
        )
        .with_text("{R}, Sacrifice this creature: It deals 2 damage to target blocking creature."),
    )
}
