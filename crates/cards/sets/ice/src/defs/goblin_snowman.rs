use crate::ids::GOBLIN_SNOWMAN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Snowman: Whenever this creature blocks, prevent all combat damage that would be dealt to and dealt by it this turn.
// {T}: This creature deals 1 damage to target creature it's blocking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SNOWMAN,
        "Goblin Snowman",
        "{3}{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::seq(vec![
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                    .combat()
                    .effect(),
                DamageShield::dealt_by(Objects::This).combat().effect(),
            ]),
        )
        .with_text("Whenever this creature blocks, prevent all combat damage that would be dealt to and dealt by it this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().in_combat_with_source(),
            )],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target creature it's blocking."),
    )
}
