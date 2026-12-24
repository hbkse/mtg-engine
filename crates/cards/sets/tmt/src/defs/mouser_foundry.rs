use crate::helpers::*;
use crate::ids::MOUSER_FOUNDRY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Mouser Foundry: When this artifact enters or leaves the battlefield, create a 1/1 colorless Robot artifact creature token.
// {4}{R}, Sacrifice this artifact: It deals 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOUSER_FOUNDRY, "Mouser Foundry", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
                vec![],
                Effect::create_tokens(token("tmt", token_ids::ROBOT_1_1_COLORLESS_ARTIFACT), 1),
            )
            .with_text("When this artifact enters or leaves the battlefield, create a 1/1 colorless Robot artifact creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}{R}"), Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::damage(3, 0),
            )
            .with_text("{4}{R}, Sacrifice this artifact: It deals 3 damage to target creature."),
        )
}
