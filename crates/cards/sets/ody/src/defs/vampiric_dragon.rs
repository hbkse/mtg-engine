use crate::helpers::*;
use crate::ids::VAMPIRIC_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vampiric Dragon: Flying
// Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.
// {1}{R}: This creature deals 1 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VAMPIRIC_DRAGON, "Vampiric Dragon", "{6}{B}{R}", &["Vampire", "Dragon"], 5, 5)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::triggered(Trigger::dies(ObjectFilter::creature().damaged_by_source()), vec![], Effect::plus_one_counters_on_self(1)).with_text("Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature."))
    .with_ability(Ability::activated(vec![mana("{1}{R}")], vec![TargetSpec::creature()], Effect::damage(1, 0)).with_text("{1}{R}: This creature deals 1 damage to target creature."))
}
