use crate::helpers::*;
use crate::ids::BARBARIAN_LUNATIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Barbarian Lunatic: {2}{R}, Sacrifice this creature: It deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARBARIAN_LUNATIC,
        "Barbarian Lunatic",
        "{2}{R}",
        &["Human", "Barbarian"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text("{2}{R}, Sacrifice this creature: It deals 2 damage to target creature."),
    )
}
