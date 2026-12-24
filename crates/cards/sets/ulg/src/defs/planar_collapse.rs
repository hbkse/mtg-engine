use crate::helpers::*;
use crate::ids::PLANAR_COLLAPSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Planar Collapse: At the beginning of your upkeep, if there are four or more creatures on the battlefield, sacrifice this enchantment and destroy all creatures. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PLANAR_COLLAPSE, "Planar Collapse", "{1}{W}")
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::AmountAtLeast { amount: count(ObjectFilter::creature()), n: 4 }, vec![], Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature()))])).with_text("At the beginning of your upkeep, if there are four or more creatures on the battlefield, sacrifice this enchantment and destroy all creatures. They can't be regenerated."))
}
