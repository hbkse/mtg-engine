use crate::helpers::*;
use crate::ids::THRAN_TURBINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Thran Turbine: At the beginning of your upkeep, you may add {C}{C}. This mana can't be spent to cast spells.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRAN_TURBINE, "Thran Turbine", "{1}")
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::Optional { effect: Box::new(Effect::ProduceMana { mana: ManaProduce::Fixed(vec![ManaType::Colorless; 2]), restriction: Some(not_for_spells()), rider: None, persistent: false }) }).with_text("At the beginning of your upkeep, you may add {C}{C}. This mana can't be spent to cast spells."))
}
