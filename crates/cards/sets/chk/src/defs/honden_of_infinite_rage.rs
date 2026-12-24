use crate::helpers::*;
use crate::ids::HONDEN_OF_INFINITE_RAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Honden of Infinite Rage: At the beginning of your upkeep, Honden of Infinite Rage deals damage to any target equal to the number of Shrines you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HONDEN_OF_INFINITE_RAGE, "Honden of Infinite Rage", "{2}{R}")
.with_subtypes(&["Shrine"])
.legendary()
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::any_target()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: shrines_you_control() }).with_text("At the beginning of your upkeep, Honden of Infinite Rage deals damage to any target equal to the number of Shrines you control."))
}
