use crate::helpers::*;
use crate::ids::CINDER_GIANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};

// Cinder Giant: At the beginning of your upkeep, this creature deals 2 damage to each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CINDER_GIANT, "Cinder Giant", "{3}{R}", &["Giant"], 5, 3).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::damage(2, DamageTo::Each(creatures_you_control().other())),
        )
        .with_text("At the beginning of your upkeep, this creature deals 2 damage to each other creature you control."),
    )
}
