use crate::helpers::*;
use crate::ids::EMBER_HAULER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ember Hauler: {1}, Sacrifice this creature: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMBER_HAULER, "Ember Hauler", "{R}{R}", &["Goblin"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("{1}, Sacrifice this creature: It deals 2 damage to any target."),
        )
}
