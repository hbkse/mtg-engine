use crate::helpers::*;
use crate::ids::IMPENDING_DISASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Impending Disaster: At the beginning of your upkeep, if there are seven or more lands on the battlefield, sacrifice this enchantment and destroy all lands.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IMPENDING_DISASTER, "Impending Disaster", "{1}{R}")
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::AmountAtLeast { amount: count(ObjectFilter::permanent().with_type(CardType::Land)), n: 7 }, vec![], Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::Destroy(Objects::Matching(ObjectFilter::permanent().with_type(CardType::Land)))])).with_text("At the beginning of your upkeep, if there are seven or more lands on the battlefield, sacrifice this enchantment and destroy all lands."))
}
