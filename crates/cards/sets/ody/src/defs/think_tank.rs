use crate::ids::THINK_TANK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Think Tank: At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THINK_TANK, "Think Tank", "{2}{U}").with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::surveil(1))
            .with_text("At the beginning of your upkeep, surveil 1."),
    )
}
