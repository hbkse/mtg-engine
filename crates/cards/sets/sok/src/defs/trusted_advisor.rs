use crate::helpers::*;
use crate::ids::TRUSTED_ADVISOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;

// Trusted Advisor: Your maximum hand size is increased by two.
// At the beginning of your upkeep, return a blue creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRUSTED_ADVISOR, "Trusted Advisor", "{U}", &["Human", "Advisor"], 1, 2)
.with_ability(Ability::Static(StaticAbility::MaximumHandSizeChange(Amount::Fixed(2))))
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], return_one_of_yours(creatures_you_control().color(Color::Blue))).with_text("At the beginning of your upkeep, return a blue creature you control to its owner's hand."))
}
