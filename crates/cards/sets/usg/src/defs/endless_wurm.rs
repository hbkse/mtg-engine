use crate::helpers::*;
use crate::ids::ENDLESS_WURM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Endless Wurm: Trample
// At the beginning of your upkeep, sacrifice this creature unless you sacrifice an enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENDLESS_WURM, "Endless Wurm", "{3}{G}{G}", &["Wurm"], 9, 9)
.with_keywords(&[Keyword::Trample])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Sacrifice { filter: ObjectFilter::permanent().with_type(CardType::Enchantment).you_control() }, then: None, otherwise: Some(Box::new(Effect::sacrifice(Objects::This))) }).with_text("At the beginning of your upkeep, sacrifice this creature unless you sacrifice an enchantment."))
}
