use crate::helpers::*;
use crate::ids::RECLUSIVE_WIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Reclusive Wight: At the beginning of your upkeep, if you control another nonland permanent, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RECLUSIVE_WIGHT, "Reclusive Wight", "{3}{B}", &["Zombie", "Minion"], 4, 4)
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), one_exists(ObjectFilter::permanent().not_type(CardType::Land).you_control().other()), vec![], Effect::sacrifice(Objects::This)).with_text("At the beginning of your upkeep, if you control another nonland permanent, sacrifice this creature."))
}
