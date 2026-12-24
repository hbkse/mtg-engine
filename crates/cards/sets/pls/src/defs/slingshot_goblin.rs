use crate::helpers::*;
use crate::ids::SLINGSHOT_GOBLIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Slingshot Goblin: {R}, {T}: This creature deals 2 damage to target blue creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLINGSHOT_GOBLIN,
        "Slingshot Goblin",
        "{2}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Blue),
            )],
            Effect::damage(2, 0),
        )
        .with_text("{R}, {T}: This creature deals 2 damage to target blue creature."),
    )
}
