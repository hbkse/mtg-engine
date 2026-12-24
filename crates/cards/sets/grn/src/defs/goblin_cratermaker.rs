use crate::helpers::*;
use crate::ids::GOBLIN_CRATERMAKER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{Predicate, TargetSpec};

// Goblin Cratermaker: {1}, Sacrifice this creature: Choose one —
// • This creature deals 2 damage to target creature.
// • Destroy target colorless nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_CRATERMAKER,
        "Goblin Cratermaker",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(vec![TargetSpec::creature()], Effect::damage(2, 0)),
                SpellMode::new(
                    vec![TargetSpec::object(nonland_permanent().with(
                        Predicate::Not(Box::new(Predicate::Color(Color::ALL.to_vec()))),
                    ))],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
            ..ActivatedAbility::new(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("{1}, Sacrifice this creature: Choose one —"),
    )
}
