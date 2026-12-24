use crate::helpers::*;
use crate::ids::CULLING_SCALES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Culling Scales: At the beginning of your upkeep, destroy target nonland permanent with the lowest mana value. (If two or more permanents are tied for lowest, target any one of them.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CULLING_SCALES, "Culling Scales", "{3}")
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::object(nonland_permanent().max_mana_value_amount(Amount::Aggregate { over: Objects::Matching(nonland_permanent()), what: Aggregate::LeastManaValue }))], Effect::Destroy(Objects::Target(0))).with_text("At the beginning of your upkeep, destroy target nonland permanent with the lowest mana value. (If two or more permanents are tied for lowest, target any one of them.)"))
}
