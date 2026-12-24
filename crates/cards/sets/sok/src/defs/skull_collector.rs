use crate::helpers::*;
use crate::ids::SKULL_COLLECTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;

// Skull Collector: At the beginning of your upkeep, return a black creature you control to its owner's hand.
// {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKULL_COLLECTOR, "Skull Collector", "{1}{B}{B}", &["Ogre", "Warrior"], 3, 3)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], return_one_of_yours(creatures_you_control().color(Color::Black))).with_text("At the beginning of your upkeep, return a black creature you control to its owner's hand."))
.with_ability(
            Ability::activated(vec![mana("{1}{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{1}{B}: Regenerate this creature."),
        )
}
