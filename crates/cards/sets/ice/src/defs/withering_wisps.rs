use crate::helpers::ice_age::{activated_fewer_times_than, only_if, snow};
use crate::helpers::*;
use crate::ids::WITHERING_WISPS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Withering Wisps: At the beginning of the end step, if no creatures are on the battlefield, sacrifice this enchantment.
// {B}: This enchantment deals 1 damage to each creature and each player. Activate no more times each turn than the number of snow Swamps you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WITHERING_WISPS,"Withering Wisps","{1}{B}{B}")
.with_ability(
// Rule 603.4: an intervening "if" clause.
Ability::triggered_if(Trigger::step_begins(Step::End, Who::Any), Condition::Not(Box::new(one_exists(ObjectFilter::creature()))), vec![], Effect::sacrifice(Objects::This)).with_text("At the beginning of the end step, if no creatures are on the battlefield, sacrifice this enchantment."))
.with_ability(only_if(Ability::activated(vec![mana("{B}")], vec![], Effect::damage(1, DamageTo::Several(vec![DamageTo::Each(ObjectFilter::creature()), DamageTo::Players(PlayerRef::EachPlayer)]))), activated_fewer_times_than(count(snow("Swamp").you_control()))).with_text("{B}: This enchantment deals 1 damage to each creature and each player. Activate no more times each turn than the number of snow Swamps you control."))
}
