use crate::helpers::*;
use crate::ids::VINDICTIVE_VAMPIRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vindictive Vampire: Whenever another creature you control dies, this creature deals 1 damage to each opponent and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VINDICTIVE_VAMPIRE, "Vindictive Vampire", "{3}{B}", &["Vampire"], 2, 3)
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().other()),
                vec![],
                Effect::seq(vec![each_opponent_damage(1), Effect::gain_life(1)]),
            )
            .with_text("Whenever another creature you control dies, this creature deals 1 damage to each opponent and you gain 1 life."),
        )
}
