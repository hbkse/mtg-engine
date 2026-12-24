use crate::helpers::*;
use crate::ids::GOBLIN_DYNAMO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin Dynamo: {T}: This creature deals 1 damage to any target.
// {X}{R}, {T}, Sacrifice this creature: It deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_DYNAMO,
        "Goblin Dynamo",
        "{5}{R}{R}",
        &["Goblin", "Mutant"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{R}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_text("{X}{R}, {T}, Sacrifice this creature: It deals X damage to any target."),
    )
}
