use crate::helpers::*;
use crate::ids::ILL_GOTTEN_INHERITANCE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ill-Gotten Inheritance: At the beginning of your upkeep, this enchantment deals 1 damage to each opponent and you gain 1 life.
// {5}{B}, Sacrifice this enchantment: It deals 4 damage to target opponent and you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ILL_GOTTEN_INHERITANCE, "Ill-Gotten Inheritance", "{3}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![each_opponent_damage(1), Effect::gain_life(1)]),
            )
            .with_text("At the beginning of your upkeep, this enchantment deals 1 damage to each opponent and you gain 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{5}{B}"), Cost::SacrificeThis],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(4),
                    },
                    Effect::gain_life(4),
                ]),
            )
            .with_text("{5}{B}, Sacrifice this enchantment: It deals 4 damage to target opponent and you gain 4 life."),
        )
}
