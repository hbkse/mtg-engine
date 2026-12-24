use crate::helpers::*;
use crate::ids::ONI_OF_WILD_PLACES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Oni of Wild Places: Haste
// At the beginning of your upkeep, return a red creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ONI_OF_WILD_PLACES, "Oni of Wild Places", "{5}{R}", &["Demon", "Spirit"], 6, 5)
.with_keywords(&[Keyword::Haste])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], return_one_of_yours(creatures_you_control().color(Color::Red))).with_text("At the beginning of your upkeep, return a red creature you control to its owner's hand."))
}
